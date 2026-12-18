use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuScope {
    Item,
    Background,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActionContext {
    pub current_directory: Option<PathBuf>,
    pub selected_paths: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuAction {
    pub id: String,
    pub label: String,
    pub scope: MenuScope,
}

pub trait ContributionHost {
    fn menu_actions(&self, scope: MenuScope) -> Vec<MenuAction>;
    fn invoke_menu_action(&mut self, action_id: &str, context: ActionContext);
    fn search(&mut self, provider_id: &str, query: String) -> Option<u64>;
}
