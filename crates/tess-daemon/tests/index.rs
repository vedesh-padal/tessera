//! Workspace walk edge cases over stdio: oversized files are skipped and
//! reported, and a symlink pointing outside the root is refused (`06 §14`).

#![cfg(unix)]

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use tess_protocol::{read_frame, write_frame};

const DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn oversized_and_escaping_files_are_reported_and_not_indexed() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("tessera-daemon-{}-{stamp}", std::process::id()));
    let outside =
        std::env::temp_dir().join(format!("tessera-outside-{}-{stamp}", std::process::id()));
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("target/debug")).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"edge\"\nversion = \"0.0.0\"\n",
    )
    .unwrap();
    fs::write(root.join("src/lib.rs"), "pub fn kept() {}\n").unwrap();
    fs::write(root.join("src/huge.rs"), vec![b'x'; 2 * 1024 * 1024 + 1]).unwrap();
    fs::write(root.join("target/debug/gen.rs"), "pub fn generated() {}\n").unwrap();
    fs::write(outside.join("secret.rs"), "pub fn secret() {}\n").unwrap();
    symlink(outside.join("secret.rs"), root.join("src/escape.rs")).unwrap();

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

    let handshake_root = root.clone();
    let (sender, receiver) = mpsc::channel();
    let handshake = thread::spawn(move || {
        let _ = sender.send(drive(&mut stdin, stdout, &handshake_root));
    });
    match receiver.recv_timeout(DEADLINE) {
        Ok(Ok(())) => {}
        Ok(Err(message)) => {
            child.kill().ok();
            let _ = handshake.join();
            let _ = fs::remove_dir_all(&root);
            let _ = fs::remove_dir_all(&outside);
            panic!("{message}");
        }
        Err(_) => {
            child.kill().ok();
            let _ = handshake.join();
            let _ = fs::remove_dir_all(&root);
            let _ = fs::remove_dir_all(&outside);
            panic!("the index handshake did not finish within {DEADLINE:?}");
        }
    }
    let status = wait_with_deadline(&mut child);
    let _ = stderr_thread.join();
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
    assert!(status.success(), "engine exited with {status}");
}

fn drive(stdin: &mut impl Write, stdout: impl Read, root: &Path) -> Result<(), String> {
    let mut reader = BufReader::new(stdout);
    send(
        stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": 1,
                "clientInfo": { "name": "index-test", "version": "0.0.0" },
                "workspaceFolders": [{ "name": "edge", "uri": format!("file://{}", root.display()) }],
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
        .ok_or_else(|| format!("index/start reply: {started}"))?
        .to_owned();

    let mut messages = Vec::new();
    let ready = loop {
        let frame = receive(&mut reader)?;
        if frame["method"] == "index/progress" {
            if frame["params"]["jobId"].as_str() != Some(job_id.as_str()) {
                return Err(format!("progress job id mismatch: {frame}"));
            }
            messages.push(
                frame["params"]["message"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            );
            continue;
        }
        if frame["method"] == "index/ready" {
            break frame;
        }
        return Err(format!("unexpected frame while indexing: {frame}"));
    };

    if !messages
        .iter()
        .any(|message| message.contains("huge.rs") && message.contains("oversized"))
    {
        return Err(format!(
            "oversized file was not reported in progress: {messages:?}"
        ));
    }
    if !messages
        .iter()
        .any(|message| message.contains("escape.rs") && message.contains("refused"))
    {
        return Err(format!(
            "escaping symlink was not reported in progress: {messages:?}"
        ));
    }
    let stats = &ready["params"]["stats"];
    if stats["files"].as_u64() != Some(1) {
        return Err(format!("only src/lib.rs should be indexed: {ready}"));
    }
    if stats["parseErrors"].as_u64() != Some(0) {
        return Err(format!("no parse errors expected: {ready}"));
    }
    if stats["byKind"]["function"].as_u64() != Some(1)
        || stats["byKind"]["workspace"].as_u64() != Some(1)
        || stats["byKind"]["crate"].as_u64() != Some(1)
        || stats["byKind"]["directory"].as_u64() != Some(1)
        || stats["nodes"].as_u64() != Some(5)
    {
        return Err(format!("unexpected graph for lib.rs: {ready}"));
    }

    send(stdin, r#"{"jsonrpc":"2.0","id":3,"method":"shutdown"}"#)?;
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
