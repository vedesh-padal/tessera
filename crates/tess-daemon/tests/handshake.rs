//! The real `tessera-engine` binary completes the handshake over stdio.
//!
//! Every wait is bounded: a stalled engine fails the test in ten seconds instead
//! of hanging CI, and stderr is drained on its own thread so a full pipe can
//! never block the child.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tess_protocol::{read_frame, write_frame, PROTOCOL_VERSION};

const DEADLINE: Duration = Duration::from_secs(10);

#[test]
fn binary_completes_the_handshake_and_exits_cleanly() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tessera-engine"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("spawn tessera-engine");

    let mut stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let mut stderr = child.stderr.take().expect("stderr");

    // Drained concurrently: a chatty engine must not fill the pipe and block.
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
            panic!("the handshake did not finish within {DEADLINE:?}");
        }
    }

    let status = wait_with_deadline(&mut child);
    let logs = stderr_thread.join().unwrap_or_default();

    assert!(status.success(), "engine exited with {status}");
    assert!(
        !logs.contains("jsonrpc"),
        "stderr must carry logs, never protocol data: {logs}"
    );
}

fn drive(stdin: &mut impl Write, stdout: impl Read) -> Result<(), String> {
    let mut reader = BufReader::new(stdout);

    send(
        stdin,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":1,"clientInfo":{"name":"integration","version":"0.0.0"},"workspaceFolders":[],"capabilities":{"webview":false,"lm":false,"git":false},"settings":{}}}"#,
    )?;
    let initialized = receive(&mut reader)?;
    if initialized["id"].as_u64() != Some(1)
        || initialized["result"]["protocolVersion"].as_u64() != Some(u64::from(PROTOCOL_VERSION))
    {
        return Err(format!("initialize reply: {initialized}"));
    }

    send(stdin, r#"{"jsonrpc":"2.0","method":"initialized"}"#)?;

    send(stdin, r#"{"jsonrpc":"2.0","id":2,"method":"health"}"#)?;
    let health = receive(&mut reader)?;
    if health["result"]["status"].as_str() != Some("ok") || !health["result"]["revision"].is_null()
    {
        return Err(format!("health reply: {health}"));
    }

    send(stdin, r#"{"jsonrpc":"2.0","id":3,"method":"shutdown"}"#)?;
    let shutdown = receive(&mut reader)?;
    if shutdown["result"] != json!({}) {
        return Err(format!("shutdown reply: {shutdown}"));
    }

    send(stdin, r#"{"jsonrpc":"2.0","method":"exit"}"#)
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
