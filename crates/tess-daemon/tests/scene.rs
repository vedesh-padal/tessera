//! `layout/scene` over stdio: the fixture scene, and unknown canvases as errors.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use tess_protocol::{read_frame, write_frame};

const DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn layout_scene_returns_the_fixture_scene_and_rejects_unknown_canvases() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/rust-small");
    let mut child = Command::new(env!("CARGO_BIN_EXE_tessera-engine"))
        .env("TESSERA_FIXTURE", &fixture)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn tessera-engine");

    let mut stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let mut stderr = child.stderr.take().expect("stderr");

    let stderr_thread = thread::spawn(move || {
        let mut logs = String::new();
        let _ = stderr.read_to_string(&mut logs);
        logs
    });

    let (sender, receiver) = mpsc::channel();
    let handshake = thread::spawn(move || {
        let _ = sender.send(drive(&mut stdin, stdout));
    });

    match receiver.recv_timeout(DEADLINE) {
        Ok(Ok(())) => {}
        Ok(Err(message)) => {
            child.kill().ok();
            let _ = handshake.join();
            panic!("{message}");
        }
        Err(_) => {
            child.kill().ok();
            let _ = handshake.join();
            panic!("the scene handshake did not finish within {DEADLINE:?}");
        }
    }

    let status = wait_with_deadline(&mut child);
    let _ = stderr_thread.join();
    assert!(status.success(), "engine exited with {status}");
}

fn drive(stdin: &mut impl Write, stdout: impl Read) -> Result<(), String> {
    let mut reader = BufReader::new(stdout);

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":1,"clientInfo":{"name":"scene-test","version":"0.0.0"},"workspaceFolders":[],"capabilities":{"webview":false,"lm":false,"git":false},"settings":{}}}"#,
    )?;
    let initialized = receive(&mut reader)?;
    if initialized["result"]["protocolVersion"].as_u64() != Some(1) {
        return Err(format!("initialize reply: {initialized}"));
    }

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":2,"method":"layout/scene","params":{"canvasId":"canvas_root","camera":{"x":0,"y":0,"zoom":1,"viewport":{"width":10000,"height":10000},"dpr":1},"level":"module","filters":{"kinds":null,"edgeKinds":[],"visibility":"all","languages":[],"tests":true,"external":true,"diff":"all","heatmap":"none"},"margin":200}}"#,
    )?;
    let scene = receive(&mut reader)?;
    let result = &scene["result"];
    if result["level"] != "module" {
        return Err(format!("level: {scene}"));
    }
    if result["nodes"].as_array().map(Vec::len) != Some(35) {
        return Err(format!("node count: {scene}"));
    }
    let has_childless_file = result["nodes"]
        .as_array()
        .is_some_and(|nodes| nodes.iter().any(|node| node["name"] == "other.rs"));
    if has_childless_file {
        return Err(format!("childless file was not hidden: {scene}"));
    }
    if result["edges"].as_array().map(Vec::len) != Some(12) {
        return Err(format!("edge count: {scene}"));
    }

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":3,"method":"layout/scene","params":{"canvasId":"canvas_root","level":"module","filters":{"kinds":null,"edgeKinds":[],"visibility":"all","languages":[],"tests":true,"external":true,"diff":"all","heatmap":"none"}}}"#,
    )?;
    let whole = receive(&mut reader)?;
    if whole["result"]["nodes"].as_array().map(Vec::len) != Some(35) {
        return Err(format!(
            "a camera-less request should return 35 nodes: {whole}"
        ));
    }

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":4,"method":"layout/scene","params":{"canvasId":"nope","camera":{"x":0,"y":0,"zoom":1,"viewport":{"width":100,"height":100},"dpr":1},"filters":{"kinds":null,"edgeKinds":[],"visibility":"all","languages":[],"tests":true,"external":true,"diff":"all","heatmap":"none"}}}"#,
    )?;
    let unknown = receive(&mut reader)?;
    if unknown["error"]["code"].as_i64() != Some(-32602) {
        return Err(format!(
            "unknown canvas should be invalid params: {unknown}"
        ));
    }
    if !unknown["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .contains("unknown canvas")
    {
        return Err(format!("unknown canvas message: {unknown}"));
    }

    send(stdin, r#"{"jsonrpc":"2.0","id":5,"method":"shutdown"}"#)?;
    let _ = receive(&mut reader)?;
    send(stdin, r#"{"jsonrpc":"2.0","method":"exit"}"#)?;
    Ok(())
}

fn send(stdin: &mut impl Write, body: &str) -> Result<(), String> {
    write_frame(stdin, body.as_bytes()).map_err(|error| format!("write frame: {error}"))
}

fn receive(reader: &mut impl BufRead) -> Result<Value, String> {
    let body = read_frame(reader)
        .map_err(|error| format!("read frame: {error}"))?
        .ok_or_else(|| "the engine closed stdout before replying".to_owned())?;
    serde_json::from_slice(&body).map_err(|error| format!("reply is not JSON: {error}"))
}

fn wait_with_deadline(child: &mut Child) -> ExitStatus {
    let deadline = Instant::now() + DEADLINE;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status,
            Ok(None) => {}
            Err(error) => panic!("wait failed: {error}"),
        }
        if Instant::now() >= deadline {
            child.kill().ok();
            let _ = child.wait();
            panic!("the engine did not exit within {DEADLINE:?}");
        }
        thread::sleep(Duration::from_millis(20));
    }
}
