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
#[allow(dead_code)]
pub enum HostRequest {
    Search {
        provider_id: String,
        query: String,
        request_id: u64,
    },
    Cancel {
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
    SearchResults {
        request_id: u64,
        results: Vec<SearchResult>,
    },
    Error {
        message: String,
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

#[allow(dead_code)]
pub fn encode<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string(value)
}

#[allow(dead_code)]
pub fn decode<'a, T: Deserialize<'a>>(line: &'a str) -> Result<T, serde_json::Error> {
    serde_json::from_str(line)
}
