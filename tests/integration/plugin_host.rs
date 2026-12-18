use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[test]
fn host_registers_contributions_and_handles_requests() {
    let plugin_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plugin_smoke");
    let mut child = Command::new(env!("CARGO_BIN_EXE_eden-plugin-host"))
        .arg(plugin_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("plugin host should start");
    let mut stdin = child.stdin.take().expect("host stdin should be available");
    let stdout = child
        .stdout
        .take()
        .expect("host stdout should be available");
    let mut output = BufReader::new(stdout);

    let mut line = String::new();
    output
        .read_line(&mut line)
        .expect("provider registration should be readable");
    assert!(line.contains("RegisterSearchProvider"));
    line.clear();
    output
        .read_line(&mut line)
        .expect("command registration should be readable");
    assert!(line.contains("RegisterCommand"));
    line.clear();
    output
        .read_line(&mut line)
        .expect("context action registration should be readable");
    assert!(line.contains("RegisterContextAction"));
    line.clear();
    output
        .read_line(&mut line)
        .expect("ready message should be readable");
    assert!(line.contains("Ready"));

    writeln!(
        stdin,
        r#"{{"type":"Search","data":{{"provider_id":"smoke","query":"eden","request_id":7}}}}"#
    )
    .expect("search request should be writable");
    stdin.flush().expect("search request should be flushed");
    line.clear();
    output
        .read_line(&mut line)
        .expect("search result should be readable");
    assert!(line.contains("SearchResults"));
    assert!(line.contains("eden.txt"));

    writeln!(stdin, r#"{{"type":"InvokeCommand","data":{{"command_id":"smoke.notify","context":{{"current_directory":"C:/Projects","selected_paths":[]}},"request_id":8}}}}"#)
        .expect("command request should be writable");
    stdin.flush().expect("command request should be flushed");
    line.clear();
    output
        .read_line(&mut line)
        .expect("command result should be readable");
    assert!(line.contains("CommandResult"));
    assert!(line.contains("C:/Projects"));

    writeln!(stdin, r#"{{"type":"InvokeContextAction","data":{{"action_id":"smoke.item_action","context":{{"current_directory":"C:/Projects","selected_paths":["C:/Projects/a.txt"]}},"request_id":9}}}}"#)
        .expect("context action request should be writable");
    stdin
        .flush()
        .expect("context action request should be flushed");
    line.clear();
    output
        .read_line(&mut line)
        .expect("context action result should be readable");
    assert!(line.contains("CommandResult"));
    assert!(line.contains("1 selected"));

    writeln!(stdin, r#"{{"type":"Shutdown"}}"#).expect("shutdown should be writable");
    stdin.flush().expect("shutdown should be flushed");
    drop(stdin);
    child.wait().expect("plugin host should exit");
}
