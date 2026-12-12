use serde::{Deserialize, Serialize};

pub const PLUGIN_API_VERSION: u32 = 1;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub entry: String,
    pub api_version: u32,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum HostRequest {
    Search {
        provider_id: String,
        query: String,
        request_id: u64,
    },
    Cancel {
        request_id: u64,
    },
    InvokeCommand {
        command_id: String,
        context: PluginContext,
        request_id: u64,
    },
    InvokeContextAction {
        action_id: String,
        context: PluginContext,
        request_id: u64,
    },
    Shutdown,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "data")]
pub enum PluginMessage {
    Ready,
    RegisterSearchProvider {
        id: String,
        name: String,
    },
    RegisterCommand {
        id: String,
        label: String,
        #[serde(default)]
        description: Option<String>,
    },
    RegisterContextAction {
        id: String,
        label: String,
        #[serde(default)]
        description: Option<String>,
        #[serde(default)]
        scope: ContextActionScope,
    },
    SearchResults {
        request_id: u64,
        results: Vec<SearchResult>,
    },
    CommandResult {
        request_id: u64,
        action: PluginAction,
    },
    Error {
        message: String,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PluginContext {
    #[serde(default)]
    pub current_directory: Option<String>,
    #[serde(default)]
    pub selected_paths: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextActionScope {
    #[default]
    Item,
    Background,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", content = "data")]
#[serde(rename_all = "snake_case")]
pub enum PluginAction {
    Notify {
        message: String,
    },
    PromptSearch {
        title: String,
        provider_id: String,
        initial_query: String,
    },
    OpenResults {
        title: String,
        #[serde(default)]
        provider_id: Option<String>,
        results: Vec<SearchResult>,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SearchResult {
    pub path: String,
    #[serde(default)]
    pub is_dir: bool,
    #[serde(default)]
    pub display_name: Option<String>,
}

pub fn encode<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string(value)
}

#[allow(dead_code)]
pub fn decode<'a, T: Deserialize<'a>>(line: &'a str) -> Result<T, serde_json::Error> {
    serde_json::from_str(line)
}

#[cfg(test)]
#[path = "../tests/unit/plugin_protocol.rs"]
mod tests;
