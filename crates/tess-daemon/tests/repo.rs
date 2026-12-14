//! Indexing the Tessera repository itself: one workspace root, 18 crate nodes,
//! no double roots, and a non-empty Module scene (`TASK-043`).

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tess_protocol::{read_frame, write_frame};

const DEADLINE: Duration = Duration::from_secs(30);

#[test]
fn the_repository_indexes_to_one_workspace_root_and_18_crates() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root");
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
        let _ = sender.send(drive(&mut stdin, stdout, &repo));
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
            panic!("the repository index did not finish within {DEADLINE:?}");
        }
    }
    let status = wait_with_deadline(&mut child);
    let _ = stderr_thread.join();
    assert!(status.success(), "engine exited with {status}");
}

fn drive(stdin: &mut impl Write, stdout: impl Read, repo: &Path) -> Result<(), String> {
    let mut reader = BufReader::new(stdout);
    send(
        stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": 1,
                "clientInfo": { "name": "repo-test", "version": "0.0.0" },
                "workspaceFolders": [{ "name": "tessera", "uri": format!("file://{}", repo.display()) }],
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

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":2,"method":"index/start","params":{"mode":"auto"}}"#,
    )?;
    let started = receive(&mut reader)?;
    let job_id = started["result"]["jobId"]
        .as_str()
        .ok_or_else(|| format!("index/start reply: {started}"))?;

    let ready = loop {
        let frame = receive(&mut reader)?;
        if frame["method"] == "index/progress" {
            if frame["params"]["jobId"].as_str() != Some(job_id) {
                return Err(format!("progress job id mismatch: {frame}"));
            }
            continue;
        }
        if frame["method"] == "index/ready" {
            break frame;
        }
        return Err(format!("unexpected frame while indexing: {frame}"));
    };
    let by_kind = &ready["params"]["stats"]["byKind"];
    if by_kind["workspace"].as_u64() != Some(1) {
        return Err(format!("expected one workspace node: {ready}"));
    }
    if by_kind["crate"].as_u64() != Some(18) {
        return Err(format!("expected 18 crate nodes: {ready}"));
    }
    if by_kind["directory"].as_u64() != Some(18) {
        return Err(format!("expected 18 src directory nodes: {ready}"));
    }

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":3,"method":"layout/scene","params":{"canvasId":"canvas_root","level":"module","filters":{"kinds":null,"edgeKinds":[],"visibility":"all","languages":[],"tests":true,"external":true,"diff":"all","heatmap":"none"}}}"#,
    )?;
    let scene = receive(&mut reader)?;
    let nodes = scene["result"]["nodes"]
        .as_array()
        .ok_or_else(|| format!("scene nodes: {scene}"))?;
    if nodes.len() <= 754 {
        return Err(format!(
            "scene did not gain workspace/crate/directory nodes: {}",
            nodes.len()
        ));
    }
    let roots: Vec<&Value> = nodes
        .iter()
        .filter(|node| node["parentId"].is_null())
        .collect();
    if roots.len() != 1 || roots[0]["kind"] != "workspace" {
        return Err(format!("expected one workspace root, got roots: {roots:?}"));
    }
    let workspace_id = roots[0]["id"].as_str().unwrap();
    if roots[0]["depth"].as_u64() != Some(0) {
        return Err(format!("workspace depth: {}", roots[0]));
    }
    let crates: Vec<&Value> = nodes
        .iter()
        .filter(|node| node["kind"] == "crate")
        .collect();
    if crates.len() != 18 {
        return Err(format!(
            "expected 18 visible crate nodes, got {}",
            crates.len()
        ));
    }
    for krate in &crates {
        if krate["parentId"].as_str() != Some(workspace_id) || krate["depth"].as_u64() != Some(1) {
            return Err(format!("crate is not a workspace child: {krate}"));
        }
    }

    send(stdin, r#"{"jsonrpc":"2.0","id":4,"method":"shutdown"}"#)?;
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
