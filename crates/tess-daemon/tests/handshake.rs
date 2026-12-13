//! The real `tessera-engine` binary completes the handshake over stdio.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};

use tess_protocol::{read_frame, write_frame, PROTOCOL_VERSION};

fn send(stdin: &mut impl Write, body: &str) {
    write_frame(stdin, body.as_bytes()).expect("write a frame");
}

fn receive(reader: &mut impl BufRead) -> serde_json::Value {
    let body = read_frame(reader)
        .expect("read a frame")
        .expect("the engine replied");
    serde_json::from_slice(&body).expect("the reply is JSON")
}

#[test]
fn binary_completes_the_handshake_and_exits_cleanly() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tessera-engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn tessera-engine");

    let mut stdin = child.stdin.take().expect("stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("stdout"));
    let mut stderr = child.stderr.take().expect("stderr");

    send(
        &mut stdin,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":1,"clientInfo":{"name":"integration","version":"0.0.0"},"workspaceFolders":[],"capabilities":{"webview":false,"lm":false,"git":false},"settings":{}}}"#,
    );
    let initialized = receive(&mut stdout);
    assert_eq!(initialized["id"], serde_json::json!(1));
    assert_eq!(
        initialized["result"]["protocolVersion"],
        serde_json::json!(PROTOCOL_VERSION)
    );

    send(&mut stdin, r#"{"jsonrpc":"2.0","id":2,"method":"health"}"#);
    let health = receive(&mut stdout);
    assert_eq!(health["result"]["status"], "ok");
    assert!(health["result"]["revision"].is_null());

    send(
        &mut stdin,
        r#"{"jsonrpc":"2.0","id":3,"method":"shutdown"}"#,
    );
    let shutdown = receive(&mut stdout);
    assert_eq!(shutdown["result"], serde_json::json!({}));

    send(&mut stdin, r#"{"jsonrpc":"2.0","method":"exit"}"#);
    drop(stdin);

    let status = child.wait().expect("wait for the engine");
    assert!(status.success(), "engine exited with {status}");

    let mut logs = String::new();
    stderr.read_to_string(&mut logs).expect("read stderr");
    assert!(
        !logs.contains("jsonrpc"),
        "stderr must carry logs, never protocol data: {logs}"
    );
}
