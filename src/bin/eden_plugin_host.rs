#[path = "../plugin_protocol.rs"]
mod plugin_protocol;

use mlua::{Lua, LuaSerdeExt, RegistryKey, Table, Value};
use plugin_protocol::{
    ContextActionScope, HostRequest, PLUGIN_API_VERSION, PluginAction, PluginContext,
    PluginManifest, PluginMessage, SearchResult, decode, encode,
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
    let provider_names: Rc<RefCell<HashMap<String, String>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let commands: Rc<RefCell<HashMap<String, RegistryKey>>> = Rc::new(RefCell::new(HashMap::new()));
    let command_metadata: Rc<RefCell<HashMap<String, (String, Option<String>)>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let context_actions: Rc<RefCell<HashMap<String, RegistryKey>>> =
        Rc::new(RefCell::new(HashMap::new()));
    let context_action_metadata: Rc<
        RefCell<HashMap<String, (String, Option<String>, ContextActionScope)>>,
    > = Rc::new(RefCell::new(HashMap::new()));
    let stdout = io::stdout();
    let mut writer = BufWriter::new(stdout);

    let search = lua.create_table()?;
    let providers_for_registration = Rc::clone(&providers);
    let names_for_registration = Rc::clone(&provider_names);
    let register_provider = lua.create_function(move |lua, provider: Table| {
        let id: String = provider.get("id")?;
        let name: String = provider.get("name")?;
        let search_function: mlua::Function = provider.get("search")?;
        let key = lua.create_registry_value(search_function)?;
        providers_for_registration
            .borrow_mut()
            .insert(id.clone(), key);
        names_for_registration
            .borrow_mut()
            .insert(id.clone(), name.clone());
        Ok((id, name))
    })?;
    search.set("register_provider", register_provider)?;

    let command_table = lua.create_table()?;
    let commands_for_registration = Rc::clone(&commands);
    let metadata_for_registration = Rc::clone(&command_metadata);
    let register_command = lua.create_function(move |lua, command: Table| {
        let id: String = command.get("id")?;
        let label: String = command.get("label")?;
        let description: Option<String> = command.get("description")?;
        let execute: mlua::Function = command.get("execute")?;
        let key = lua.create_registry_value(execute)?;
        commands_for_registration
            .borrow_mut()
            .insert(id.clone(), key);
        metadata_for_registration
            .borrow_mut()
            .insert(id.clone(), (label.clone(), description));
        Ok((id, label))
    })?;
    command_table.set("register", register_command)?;

    let context_table = lua.create_table()?;
    let actions_for_registration = Rc::clone(&context_actions);
    let metadata_for_registration = Rc::clone(&context_action_metadata);
    let register_context_action = lua.create_function(move |lua, action: Table| {
        let id: String = action.get("id")?;
        let label: String = action.get("label")?;
        let description: Option<String> = action.get("description")?;
        let scope = match action.get::<Option<String>>("scope")?.as_deref() {
            Some("background") => ContextActionScope::Background,
            _ => ContextActionScope::Item,
        };
        let execute: mlua::Function = action.get("execute")?;
        let key = lua.create_registry_value(execute)?;
        actions_for_registration
            .borrow_mut()
            .insert(id.clone(), key);
        metadata_for_registration
            .borrow_mut()
            .insert(id.clone(), (label.clone(), description, scope));
        Ok((id, label))
    })?;
    context_table.set("register", register_context_action)?;

    let eden = lua.create_table()?;
    eden.set("search", search)?;
    eden.set("commands", command_table)?;
    eden.set("context_menu", context_table)?;
    lua.globals().set("eden", eden)?;

    let entry = fs::read_to_string(plugin_dir.join(&manifest.entry))?;
    lua.load(&entry).set_name(manifest.entry.as_str()).exec()?;

    let mut registrations: Vec<(String, String)> = provider_names
        .borrow()
        .iter()
        .map(|(id, name)| (id.clone(), name.clone()))
        .collect();
    registrations.sort_by(|left, right| left.0.cmp(&right.0));
    for (id, name) in registrations {
        send_message(
            &mut writer,
            &PluginMessage::RegisterSearchProvider { id, name },
        )?;
    }
    let mut command_registrations: Vec<(String, String, Option<String>)> = command_metadata
        .borrow()
        .iter()
        .map(|(id, (label, description))| (id.clone(), label.clone(), description.clone()))
        .collect();
    command_registrations.sort_by(|left, right| left.0.cmp(&right.0));
    for (id, label, description) in command_registrations {
        send_message(
            &mut writer,
            &PluginMessage::RegisterCommand {
                id,
                label,
                description,
            },
        )?;
    }
    let mut context_registrations: Vec<(String, String, Option<String>, ContextActionScope)> =
        context_action_metadata
            .borrow()
            .iter()
            .map(|(id, (label, description, scope))| {
                (id.clone(), label.clone(), description.clone(), *scope)
            })
            .collect();
    context_registrations.sort_by(|left, right| left.0.cmp(&right.0));
    for (id, label, description, scope) in context_registrations {
        send_message(
            &mut writer,
            &PluginMessage::RegisterContextAction {
                id,
                label,
                description,
                scope,
            },
        )?;
    }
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
            HostRequest::InvokeCommand {
                command_id,
                context,
                request_id,
            } => {
                let function: mlua::Function = {
                    let commands = commands.borrow();
                    let Some(key) = commands.get(&command_id) else {
                        send_message(
                            &mut writer,
                            &PluginMessage::Error {
                                message: format!("unknown command: {command_id}"),
                            },
                        )?;
                        continue;
                    };
                    lua.registry_value(key)?
                };
                let context_value = lua.to_value(&PluginContext {
                    current_directory: context.current_directory,
                    selected_paths: context.selected_paths,
                })?;
                let action: PluginAction = lua.from_value(function.call(context_value)?)?;
                send_message(
                    &mut writer,
                    &PluginMessage::CommandResult { request_id, action },
                )?;
            }
            HostRequest::InvokeContextAction {
                action_id,
                context,
                request_id,
            } => {
                let function: mlua::Function = {
                    let actions = context_actions.borrow();
                    let Some(key) = actions.get(&action_id) else {
                        send_message(
                            &mut writer,
                            &PluginMessage::Error {
                                message: format!("unknown context action: {action_id}"),
                            },
                        )?;
                        continue;
                    };
                    lua.registry_value(key)?
                };
                let context_value = lua.to_value(&context)?;
                let action: PluginAction = lua.from_value(function.call(context_value)?)?;
                send_message(
                    &mut writer,
                    &PluginMessage::CommandResult { request_id, action },
                )?;
            }
            HostRequest::Shutdown => break,
        }
    }

    Ok(())
}
