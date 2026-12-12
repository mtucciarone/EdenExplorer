use super::*;

#[test]
fn command_registration_round_trips() {
    let message = PluginMessage::RegisterCommand {
        id: "everything.search".to_string(),
        label: "Search Everything".to_string(),
        description: Some("Search the current directory".to_string()),
    };

    let encoded = encode(&message).expect("message should serialize");
    let decoded: PluginMessage = decode(&encoded).expect("message should deserialize");

    assert!(matches!(
        decoded,
        PluginMessage::RegisterCommand { id, label, .. }
            if id == "everything.search" && label == "Search Everything"
    ));
}

#[test]
fn command_invocation_preserves_context_and_request_id() {
    let request = HostRequest::InvokeCommand {
        command_id: "everything.search".to_string(),
        context: PluginContext {
            current_directory: Some("C:/Projects".to_string()),
            selected_paths: vec!["C:/Projects/report.docx".to_string()],
        },
        request_id: 42,
    };

    let encoded = encode(&request).expect("request should serialize");
    let decoded: HostRequest = decode(&encoded).expect("request should deserialize");

    assert!(matches!(
        decoded,
        HostRequest::InvokeCommand { command_id, context, request_id }
            if command_id == "everything.search"
                && context.current_directory.as_deref() == Some("C:/Projects")
                && context.selected_paths == vec!["C:/Projects/report.docx".to_string()]
                && request_id == 42
    ));
}

#[test]
fn context_action_registration_round_trips() {
    let message = PluginMessage::RegisterContextAction {
        id: "everything.search_here".to_string(),
        label: "Search here".to_string(),
        description: None,
        scope: ContextActionScope::Item,
    };

    let encoded = encode(&message).expect("message should serialize");
    let decoded: PluginMessage = decode(&encoded).expect("message should deserialize");

    assert!(matches!(
        decoded,
        PluginMessage::RegisterContextAction { id, scope, .. }
            if id == "everything.search_here" && matches!(scope, ContextActionScope::Item)
    ));
}

#[test]
fn virtual_result_action_preserves_provider_and_records() {
    let action = PluginAction::OpenResults {
        title: "Everything results".to_string(),
        provider_id: Some("everything".to_string()),
        results: vec![SearchResult {
            path: "C:/Projects/report.docx".to_string(),
            is_dir: false,
            display_name: Some("report.docx".to_string()),
        }],
    };

    let encoded = encode(&action).expect("action should serialize");
    let decoded: PluginAction = decode(&encoded).expect("action should deserialize");

    assert!(matches!(
        decoded,
        PluginAction::OpenResults { provider_id, results, .. }
            if provider_id.as_deref() == Some("everything")
                && results[0].path == "C:/Projects/report.docx"
    ));
}

#[test]
fn prompt_search_action_preserves_initial_query() {
    let action = PluginAction::PromptSearch {
        title: "Search with Everything".to_string(),
        provider_id: "everything".to_string(),
        initial_query: "path:C:/Projects".to_string(),
    };

    let encoded = encode(&action).expect("action should serialize");
    let decoded: PluginAction = decode(&encoded).expect("action should deserialize");

    assert!(matches!(
        decoded,
        PluginAction::PromptSearch { provider_id, initial_query, .. }
            if provider_id == "everything" && initial_query == "path:C:/Projects"
    ));
}
