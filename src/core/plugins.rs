use crate::plugin_protocol::{
    PLUGIN_API_VERSION, PluginManifest, PluginMessage, SearchResult, encode,
};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;

pub struct PluginManager {
    processes: Vec<PluginProcess>,
    messages: Receiver<PluginEvent>,
    pub search_providers: HashMap<String, String>,
    pub search_results: HashMap<u64, Vec<SearchResult>>,
    next_request_id: u64,
}

struct PluginProcess {
    plugin_id: String,
    child: Child,
    #[allow(dead_code)]
    stdin: ChildStdin,
}

struct PluginEvent {
    plugin_id: String,
    message: Result<PluginMessage, String>,
}

impl PluginManager {
    pub fn start() -> Self {
        let (sender, messages) = mpsc::channel();
        let mut manager = Self {
            processes: Vec::new(),
            messages,
            search_providers: HashMap::new(),
            search_results: HashMap::new(),
            next_request_id: 1,
        };

        let Some(plugin_root) = plugin_root() else {
            return manager;
        };
        let Some(host_path) = plugin_host_path() else {
            eprintln!("Unable to locate eden-plugin-host executable");
            return manager;
        };
        let Ok(entries) = fs::read_dir(plugin_root) else {
            return manager;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            let manifest_path = path.join("plugin.toml");
            let Ok(manifest_text) = fs::read_to_string(&manifest_path) else {
                continue;
            };
            let Ok(manifest) = toml::from_str::<PluginManifest>(&manifest_text) else {
                eprintln!("Invalid plugin manifest: {}", manifest_path.display());
                continue;
            };
            if manifest.api_version != PLUGIN_API_VERSION {
                eprintln!(
                    "Unsupported plugin API version in {}",
                    manifest_path.display()
                );
                continue;
            }
            let Ok(mut child) = Command::new(&host_path)
                .arg(&path)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
            else {
                eprintln!("Unable to start plugin: {}", manifest.name);
                continue;
            };
            let Some(stdout) = child.stdout.take() else {
                continue;
            };
            let Some(stdin) = child.stdin.take() else {
                continue;
            };
            let plugin_id = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| manifest.name.clone());
            let event_sender = sender.clone();
            let reader_plugin_id = plugin_id.clone();
            thread::spawn(move || {
                for line in BufReader::new(stdout).lines() {
                    let message = line.map_err(|error| error.to_string()).and_then(|line| {
                        serde_json::from_str::<PluginMessage>(&line)
                            .map_err(|error| error.to_string())
                    });
                    if event_sender
                        .send(PluginEvent {
                            plugin_id: reader_plugin_id.clone(),
                            message,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            });
            manager.processes.push(PluginProcess {
                plugin_id,
                child,
                stdin,
            });
        }

        manager
    }

    pub fn poll(&mut self) {
        for event in self.messages.try_iter() {
            match event.message {
                Ok(PluginMessage::RegisterSearchProvider { id, name }) => {
                    self.search_providers
                        .insert(format!("{}:{id}", event.plugin_id), name);
                }
                Ok(PluginMessage::SearchResults {
                    request_id,
                    results,
                }) => {
                    self.search_results.insert(request_id, results);
                }
                Ok(PluginMessage::Ready) => {}
                Ok(PluginMessage::Error { message }) => {
                    eprintln!("Plugin {}: {message}", event.plugin_id);
                }
                Err(error) => eprintln!("Plugin {}: {error}", event.plugin_id),
            }
        }
    }

    #[allow(dead_code)]
    pub fn send_search(&mut self, provider_id: &str, query: String) -> Option<u64> {
        let Some((plugin_id, provider_name)) = provider_id.split_once(':') else {
            return None;
        };
        let request_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        let request = crate::plugin_protocol::HostRequest::Search {
            provider_id: provider_name.to_string(),
            query,
            request_id,
        };
        let Ok(encoded) = encode(&request) else {
            return None;
        };
        for process in self
            .processes
            .iter_mut()
            .filter(|process| process.plugin_id == plugin_id)
        {
            let _ = writeln!(process.stdin, "{encoded}");
            let _ = process.stdin.flush();
        }
        Some(request_id)
    }
}

impl Drop for PluginManager {
    fn drop(&mut self) {
        for process in &mut self.processes {
            let _ = process.child.kill();
            let _ = process.child.wait();
        }
    }
}

fn plugin_root() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join("ExplorerEden").join("plugins"))
}

fn plugin_host_path() -> Option<PathBuf> {
    Some(
        std::env::current_exe()
            .ok()?
            .parent()?
            .join(if cfg!(windows) {
                "eden-plugin-host.exe"
            } else {
                "eden-plugin-host"
            }),
    )
}
