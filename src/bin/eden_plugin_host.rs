#[path = "../plugin_protocol.rs"]
mod plugin_protocol;

use mlua::{Lua, LuaSerdeExt, RegistryKey, Table, Value};
use plugin_protocol::{
    HostRequest, PLUGIN_API_VERSION, PluginManifest, PluginMessage, SearchResult, decode, encode,
};
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Deserialize)]
struct LuaSearchResult {
    path: String,
    #[serde(default)]
    is_dir: bool,
    #[serde(default)]
    display_name: Option<String>,
}

fn send_message(writer: &mut BufWriter<io::Stdout>, message: &PluginMessage) -> io::Result<()> {
    let encoded = encode(message).map_err(io::Error::other)?;
    writeln!(writer, "{encoded}")?;
    writer.flush()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let plugin_dir = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("plugin directory argument is required")?;
    let manifest: PluginManifest =
        toml::from_str(&fs::read_to_string(plugin_dir.join("plugin.toml"))?)?;
    if manifest.api_version != PLUGIN_API_VERSION {
        return Err(format!("unsupported plugin API version {}", manifest.api_version).into());
    }

    let lua = Lua::new();
    let providers: Rc<RefCell<HashMap<String, RegistryKey>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout);

    let search = lua.create_table()?;
    let providers_for_registration = Rc::clone(&providers);
    let register_provider = lua.create_function(move |lua, provider: Table| {
        let id: String = provider.get("id")?;
        let name: String = provider.get("name")?;
        let search_function: mlua::Function = provider.get("search")?;
        let key = lua.create_registry_value(search_function)?;
        providers_for_registration
            .borrow_mut()
            .insert(id.clone(), key);
        Ok((id, name))
    })?;
    search.set("register_provider", register_provider)?;

    let eden = lua.create_table()?;
    eden.set("search", search)?;
    lua.globals().set("eden", eden)?;

    let entry = fs::read_to_string(plugin_dir.join(&manifest.entry))?;
    lua.load(&entry).set_name(manifest.entry.as_str()).exec()?;

    send_message(&mut writer, &PluginMessage::Ready)?;

    let stdin = io::stdin();
    for line in BufReader::new(stdin.lock()).lines() {
        let line = line?;
        let request: HostRequest = match decode(&line) {
            Ok(request) => request,
            Err(error) => {
                send_message(
                    &mut writer,
                    &PluginMessage::Error {
                        message: error.to_string(),
                    },
                )?;
                continue;
            }
        };

        match request {
            HostRequest::Search {
                provider_id,
                query,
                request_id,
            } => {
                let function: mlua::Function = {
                    let providers = providers.borrow();
                    let Some(key) = providers.get(&provider_id) else {
                        send_message(
                            &mut writer,
                            &PluginMessage::Error {
                                message: format!("unknown search provider: {provider_id}"),
                            },
                        )?;
                        continue;
                    };
                    lua.registry_value(key)?
                };
                let value: Value = function.call(query)?;
                let results: Vec<LuaSearchResult> = lua.from_value(value)?;
                send_message(
                    &mut writer,
                    &PluginMessage::SearchResults {
                        request_id,
                        results: results
                            .into_iter()
                            .map(|result| SearchResult {
                                path: result.path,
                                is_dir: result.is_dir,
                                display_name: result.display_name,
                            })
                            .collect(),
                    },
                )?;
            }
            HostRequest::Cancel { .. } => {}
            HostRequest::Shutdown => break,
        }
    }

    Ok(())
}
