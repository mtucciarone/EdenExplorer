use crate::core::contributions::{ActionContext, ContributionHost, MenuAction, MenuScope};
use crate::plugin_protocol::{
    ContextActionScope, HostRequest, PLUGIN_API_VERSION, PluginAction, PluginContext,
    PluginManifest, PluginMessage, SearchResult, encode,
};
use std::collections::HashMap;
use std::collections::HashSet;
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
    pub command_results: HashMap<u64, PluginAction>,
    pub commands: HashMap<String, PluginCommand>,
    pub context_actions: HashMap<String, PluginContextAction>,
    pub plugin_statuses: HashMap<String, PluginStatus>,
    pub diagnostics: Vec<PluginDiagnostic>,
    pub installed_plugins: Vec<PluginInfo>,
    disabled_plugins: HashSet<String>,
    request_plugins: HashMap<u64, String>,
    canceled_requests: std::collections::HashSet<u64>,
    next_request_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginCommand {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginContextAction {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
    pub scope: ContextActionScope,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginStatus {
    Loading,
    Ready,
    Error,
    Disabled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginDiagnostic {
    pub plugin_id: String,
    pub message: String,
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
            command_results: HashMap::new(),
            commands: HashMap::new(),
            context_actions: HashMap::new(),
            plugin_statuses: HashMap::new(),
            diagnostics: Vec::new(),
            installed_plugins: Vec::new(),
            disabled_plugins: load_disabled_plugins(),
            request_plugins: HashMap::new(),
            canceled_requests: std::collections::HashSet::new(),
            next_request_id: 1,
        };

        let Some(plugin_root) = plugin_root() else {
            manager.record_error("system", "Unable to locate the plugin directory");
            return manager;
        };
        let Some(host_path) = plugin_host_path() else {
            manager.record_error("system", "Unable to locate eden-plugin-host executable");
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
            let plugin_id = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path.display().to_string());
            let Ok(manifest_text) = fs::read_to_string(&manifest_path) else {
                manager.record_error(&plugin_id, "Unable to read plugin.toml");
                continue;
            };
            let Ok(manifest) = toml::from_str::<PluginManifest>(&manifest_text) else {
                manager.record_error(&plugin_id, "Invalid plugin manifest");
                continue;
            };
            if manifest.api_version != PLUGIN_API_VERSION {
                manager.record_error(
                    &plugin_id,
                    &format!("Unsupported plugin API version {}", manifest.api_version),
                );
                continue;
            }
            let enabled = !manager.disabled_plugins.contains(&plugin_id);
            manager.installed_plugins.push(PluginInfo {
                id: plugin_id.clone(),
                name: manifest.name.clone(),
                version: manifest.version.clone(),
                enabled,
            });
            if !enabled {
                manager
                    .plugin_statuses
                    .insert(plugin_id, PluginStatus::Disabled);
                continue;
            }
            manager
                .plugin_statuses
                .insert(plugin_id.clone(), PluginStatus::Loading);
            let Ok(mut child) = Command::new(&host_path)
                .arg(&path)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::inherit())
                .spawn()
            else {
                manager.record_error(
                    &plugin_id,
                    &format!("Unable to start plugin: {}", manifest.name),
                );
                continue;
            };
            let Some(stdout) = child.stdout.take() else {
                manager.record_error(&plugin_id, "Plugin host did not provide stdout");
                continue;
            };
            let Some(stdin) = child.stdin.take() else {
                manager.record_error(&plugin_id, "Plugin host did not provide stdin");
                continue;
            };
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
        let events: Vec<_> = self.messages.try_iter().collect();
        for event in events {
            let plugin_id = event.plugin_id;
            match event.message {
                Ok(PluginMessage::RegisterSearchProvider { id, name }) => {
                    self.search_providers
                        .insert(format!("{plugin_id}:{id}"), name);
                }
                Ok(PluginMessage::RegisterCommand {
                    id,
                    label,
                    description,
                }) => {
                    let namespaced_id = format!("{plugin_id}:{id}");
                    self.commands.insert(
                        namespaced_id.clone(),
                        PluginCommand {
                            id: namespaced_id,
                            label,
                            description,
                        },
                    );
                }
                Ok(PluginMessage::RegisterContextAction {
                    id,
                    label,
                    description,
                    scope,
                }) => {
                    let namespaced_id = format!("{plugin_id}:{id}");
                    self.context_actions.insert(
                        namespaced_id.clone(),
                        PluginContextAction {
                            id: namespaced_id,
                            label,
                            description,
                            scope,
                        },
                    );
                }
                Ok(PluginMessage::SearchResults {
                    request_id,
                    results,
                }) => {
                    self.request_plugins.remove(&request_id);
                    if self.canceled_requests.remove(&request_id) {
                        continue;
                    }
                    self.search_results.insert(request_id, results);
                }
                Ok(PluginMessage::Ready) => {
                    self.plugin_statuses.insert(plugin_id, PluginStatus::Ready);
                }
                Ok(PluginMessage::CommandResult {
                    request_id,
                    mut action,
                }) => {
                    self.request_plugins.remove(&request_id);
                    if self.canceled_requests.remove(&request_id) {
                        continue;
                    }
                    if let PluginAction::PromptSearch { provider_id, .. } = &mut action {
                        *provider_id = format!("{plugin_id}:{provider_id}");
                    }
                    self.command_results.insert(request_id, action);
                }
                Ok(PluginMessage::Error { message }) => {
                    self.record_error(&plugin_id, &message);
                }
                Err(error) => self.record_error(&plugin_id, &error),
            }
        }
    }

    #[allow(dead_code)]
    pub fn send_search(&mut self, provider_id: &str, query: String) -> Option<u64> {
        let Some((plugin_id, provider_name)) = provider_id.split_once(':') else {
            return None;
        };
        let request_id = self.next_request_id();
        let request = HostRequest::Search {
            provider_id: provider_name.to_string(),
            query,
            request_id,
        };
        if self.send_request(plugin_id, request) {
            self.request_plugins
                .insert(request_id, plugin_id.to_string());
            Some(request_id)
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn invoke_command(&mut self, command_id: &str, context: PluginContext) -> Option<u64> {
        let (plugin_id, command_id) = command_id.split_once(':')?;
        let request_id = self.next_request_id();
        let request = HostRequest::InvokeCommand {
            command_id: command_id.to_string(),
            context,
            request_id,
        };
        if self.send_request(plugin_id, request) {
            self.request_plugins
                .insert(request_id, plugin_id.to_string());
            Some(request_id)
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn invoke_context_action(
        &mut self,
        action_id: &str,
        context: PluginContext,
    ) -> Option<u64> {
        let (plugin_id, action_id) = action_id.split_once(':')?;
        let request_id = self.next_request_id();
        let request = HostRequest::InvokeContextAction {
            action_id: action_id.to_string(),
            context,
            request_id,
        };
        if self.send_request(plugin_id, request) {
            self.request_plugins
                .insert(request_id, plugin_id.to_string());
            Some(request_id)
        } else {
            None
        }
    }

    #[allow(dead_code)]
    pub fn cancel_request(&mut self, request_id: u64) -> bool {
        let Some(plugin_id) = self.request_plugins.remove(&request_id) else {
            return false;
        };
        let sent = self.send_request(&plugin_id, HostRequest::Cancel { request_id });
        if sent {
            self.canceled_requests.insert(request_id);
        }
        sent
    }

    pub fn take_command_result(&mut self) -> Option<PluginAction> {
        let request_id = self.command_results.keys().next().copied()?;
        self.command_results.remove(&request_id)
    }

    pub fn has_pending_requests(&self) -> bool {
        !self.request_plugins.is_empty()
    }

    pub fn take_search_result(&mut self) -> Option<(u64, Vec<SearchResult>)> {
        let request_id = self.search_results.keys().next().copied()?;
        self.search_results
            .remove(&request_id)
            .map(|results| (request_id, results))
    }

    pub fn set_plugin_enabled(&mut self, plugin_id: &str, enabled: bool) -> bool {
        let Some(plugin) = self
            .installed_plugins
            .iter_mut()
            .find(|plugin| plugin.id == plugin_id)
        else {
            return false;
        };
        plugin.enabled = enabled;
        if enabled {
            self.disabled_plugins.remove(plugin_id);
        } else {
            self.disabled_plugins.insert(plugin_id.to_string());
        }
        save_disabled_plugins(&self.disabled_plugins);
        true
    }

    fn next_request_id(&mut self) -> u64 {
        let request_id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        request_id
    }

    fn send_request(&mut self, plugin_id: &str, request: HostRequest) -> bool {
        let Ok(encoded) = encode(&request) else {
            return false;
        };
        let Some(process) = self
            .processes
            .iter_mut()
            .find(|process| process.plugin_id == plugin_id)
        else {
            return false;
        };
        writeln!(process.stdin, "{encoded}")
            .and_then(|_| process.stdin.flush())
            .is_ok()
    }

    fn record_error(&mut self, plugin_id: &str, message: &str) {
        self.plugin_statuses
            .insert(plugin_id.to_string(), PluginStatus::Error);
        self.diagnostics.push(PluginDiagnostic {
            plugin_id: plugin_id.to_string(),
            message: message.to_string(),
        });
        eprintln!("Plugin {plugin_id}: {message}");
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

impl ContributionHost for PluginManager {
    fn menu_actions(&self, scope: MenuScope) -> Vec<MenuAction> {
        self.context_actions
            .values()
            .filter(|action| {
                matches!(
                    (scope, action.scope),
                    (MenuScope::Item, ContextActionScope::Item)
                        | (MenuScope::Background, ContextActionScope::Background)
                )
            })
            .map(|action| MenuAction {
                id: action.id.clone(),
                label: action.label.clone(),
                scope,
            })
            .collect()
    }

    fn invoke_menu_action(&mut self, action_id: &str, context: ActionContext) {
        let protocol_context = PluginContext {
            current_directory: context
                .current_directory
                .map(|path| path.to_string_lossy().into_owned()),
            selected_paths: context
                .selected_paths
                .into_iter()
                .map(|path| path.to_string_lossy().into_owned())
                .collect(),
        };
        let _ = self.invoke_context_action(action_id, protocol_context);
    }

    fn search(&mut self, provider_id: &str, query: String) -> Option<u64> {
        self.send_search(provider_id, query)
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

fn disabled_plugins_path() -> Option<PathBuf> {
    Some(
        dirs::data_local_dir()?
            .join("ExplorerEden")
            .join("disabled_plugins.json"),
    )
}

fn load_disabled_plugins() -> HashSet<String> {
    disabled_plugins_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| serde_json::from_str::<Vec<String>>(&text).ok())
        .unwrap_or_default()
        .into_iter()
        .collect()
}

fn save_disabled_plugins(disabled_plugins: &HashSet<String>) {
    let Some(path) = disabled_plugins_path() else {
        return;
    };
    let Some(parent) = path.parent() else {
        return;
    };
    if fs::create_dir_all(parent).is_err() {
        return;
    }
    let mut ids: Vec<_> = disabled_plugins.iter().cloned().collect();
    ids.sort();
    if let Ok(text) = serde_json::to_string_pretty(&ids) {
        let _ = fs::write(path, text);
    }
}
