//! `layout/scene` over stdio: `-32000` before `index/ready`, then the indexed
//! fixture scene, and unknown canvases as errors.

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tess_protocol::{read_frame, write_frame};

const DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn layout_scene_waits_for_index_ready_and_serves_the_fixture_scene() {
    let fixture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/rust-small")
        .canonicalize()
        .expect("fixture root");
    let mut child = Command::new(env!("CARGO_BIN_EXE_tessera-engine"))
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
        let _ = sender.send(drive(&mut stdin, stdout, &fixture));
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

fn drive(stdin: &mut impl Write, stdout: impl Read, fixture: &Path) -> Result<(), String> {
    let mut reader = BufReader::new(stdout);

    send(
        stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": 1,
                "clientInfo": { "name": "scene-test", "version": "0.0.0" },
                "workspaceFolders": [{ "name": "rust-small", "uri": format!("file://{}", fixture.display()) }],
                "capabilities": { "webview": false, "lm": false, "git": false },
                "settings": {}
            }
        })
        .to_string(),
    )?;
    let initialized = receive(&mut reader)?;
    if initialized["result"]["protocolVersion"].as_u64() != Some(1) {
        return Err(format!("initialize reply: {initialized}"));
    }

    let scene_request = |id: u64, canvas: &str, with_camera: bool| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "layout/scene",
            "params": {
                "canvasId": canvas,
                "camera": if with_camera {
                    Some(json!({ "x": 0, "y": 0, "zoom": 1, "viewport": { "width": 10000, "height": 10000 }, "dpr": 1 }))
                } else {
                    None
                },
                "level": "module",
                "filters": {
                    "kinds": null,
                    "edgeKinds": [],
                    "visibility": "all",
                    "languages": [],
                    "tests": true,
                    "external": true,
                    "diff": "all",
                    "heatmap": "none"
                },
                "margin": 200
            }
        })
        .to_string()
    };

    send(stdin, &scene_request(2, "canvas_root", true))?;
    let before = receive(&mut reader)?;
    if before["error"]["code"].as_i64() != Some(-32000) {
        return Err(format!(
            "layout/scene before ready should be -32000: {before}"
        ));
    }
    if before["error"]["message"]
        .as_str()
        .unwrap_or_default()
        .contains("unknown canvas")
    {
        return Err(format!(
            "before ready was reported as unknown canvas: {before}"
        ));
    }

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":3,"method":"index/start","params":{"mode":"auto"}}"#,
    )?;
    let started = receive(&mut reader)?;
    let job_id = started["result"]["jobId"]
        .as_str()
        .ok_or_else(|| format!("index/start reply: {started}"))?
        .to_owned();
    if job_id != "idx_1" {
        return Err(format!("unexpected job id: {started}"));
    }

    let mut last_stage = 0usize;
    let stages = ["discover", "parse", "layout"];
    loop {
        let frame = receive(&mut reader)?;
        if frame["method"] == "index/progress" {
            let params = &frame["params"];
            if params["jobId"].as_str() != Some(job_id.as_str()) {
                return Err(format!("progress job id mismatch: {frame}"));
            }
            let stage = params["stage"]
                .as_str()
                .ok_or_else(|| format!("progress stage: {frame}"))?;
            let position = stages
                .iter()
                .position(|candidate| *candidate == stage)
                .ok_or_else(|| format!("unexpected stage: {frame}"))?;
            if position < last_stage {
                return Err(format!("progress went backwards: {frame}"));
            }
            last_stage = position;
            continue;
        }
        if frame["method"] == "index/ready" {
            let params = &frame["params"];
            if params["revision"].as_u64() != Some(1) {
                return Err(format!("ready revision: {frame}"));
            }
            if params["cached"].as_bool() != Some(false) {
                return Err(format!("ready cached: {frame}"));
            }
            if params["stats"]["nodes"].as_u64() != Some(39) {
                return Err(format!("golden node count mismatch: {frame}"));
            }
            if params["stats"]["edges"].as_u64() != Some(72) {
                return Err(format!("golden edge count mismatch: {frame}"));
            }
            break;
        }
        return Err(format!("unexpected frame while indexing: {frame}"));
    }

    send(stdin, &scene_request(4, "canvas_root", true))?;
    let scene = receive(&mut reader)?;
    let result = &scene["result"];
    if result["level"] != "module" {
        return Err(format!("level: {scene}"));
    }
    if result["nodes"].as_array().map(Vec::len) != Some(38) {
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

    send(stdin, &scene_request(5, "canvas_root", false))?;
    let whole = receive(&mut reader)?;
    if whole["result"]["nodes"].as_array().map(Vec::len) != Some(38) {
        return Err(format!(
            "a camera-less request should return 38 nodes: {whole}"
        ));
    }

    send(stdin, &scene_request(6, "nope", true))?;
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

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":7,"method":"index/start","params":{"mode":"full"}}"#,
    )?;
    let second = receive(&mut reader)?;
    if second["result"]["jobId"].as_str() != Some(job_id.as_str()) {
        return Err(format!(
            "second index/start should return the same job: {second}"
        ));
    }
    send(stdin, r#"{"jsonrpc":"2.0","id":8,"method":"health"}"#)?;
    let health = receive(&mut reader)?;
    if health["id"].as_u64() != Some(8) || health["result"]["revision"].as_u64() != Some(1) {
        return Err(format!(
            "second index/start must be a no-op; next frame should be health: {health}"
        ));
    }

    send(stdin, r#"{"jsonrpc":"2.0","id":9,"method":"shutdown"}"#)?;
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
