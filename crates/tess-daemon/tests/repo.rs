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
    for node in nodes {
        if !node["codeLines"].is_null() || !node["codeStartLine"].is_null() {
            return Err(format!("module scene leaked code lines: {node}"));
        }
    }

    let scene_request = |id: u64, level: &str| {
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "layout/scene",
            "params": {
                "canvasId": "canvas_root",
                "level": level,
                "filters": {
                    "kinds": null,
                    "edgeKinds": [],
                    "visibility": "all",
                    "languages": [],
                    "tests": true,
                    "external": true,
                    "diff": "all",
                    "heatmap": "none"
                }
            }
        })
        .to_string()
    };
    let module_nodes = nodes.clone();
    let module_ids: std::collections::BTreeSet<String> = module_nodes
        .iter()
        .filter_map(|node| node["id"].as_str().map(str::to_owned))
        .collect();
    let module_edges: std::collections::BTreeSet<String> = scene["result"]["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|edge| edge["id"].as_str().map(str::to_owned))
        .collect();
    let module_center = workspace_center(&scene["result"])?;

    send(stdin, &scene_request(4, "architecture"))?;
    let architecture = receive(&mut reader)?;
    let architecture_result = &architecture["result"];
    if architecture_result["level"] != "architecture" {
        return Err(format!("architecture level: {architecture}"));
    }
    let architecture_nodes = architecture_result["nodes"]
        .as_array()
        .ok_or_else(|| format!("architecture nodes: {architecture}"))?;
    let mut workspace_count = 0;
    let mut crate_count = 0;
    let mut directory_count = 0;
    let mut crate_fan_in = 0usize;
    let mut crate_fan_out = 0usize;
    for node in architecture_nodes {
        match node["kind"].as_str() {
            Some("workspace") => workspace_count += 1,
            Some("crate") => {
                crate_count += 1;
                if node["metrics"]["fanIn"].as_u64().unwrap_or(0) > 0 {
                    crate_fan_in += 1;
                }
                if node["metrics"]["fanOut"].as_u64().unwrap_or(0) > 0 {
                    crate_fan_out += 1;
                }
            }
            Some("directory") => directory_count += 1,
            other => return Err(format!("architecture leaked node kind {other:?}: {node}")),
        }
        if node["fileCount"].is_null() || node["density"].is_null() {
            return Err(format!("architecture card missing stats: {node}"));
        }
        if node["density"].as_array().map(Vec::len).unwrap_or(99) > 12 {
            return Err(format!("density strip over 12 ticks: {node}"));
        }
        if !node["codeLines"].is_null() || !node["codeStartLine"].is_null() {
            return Err(format!("architecture scene leaked code lines: {node}"));
        }
    }
    if workspace_count != 1 || crate_count != 18 || directory_count != 18 {
        return Err(format!(
            "architecture composition: {workspace_count} workspace, {crate_count} crates, {directory_count} directories"
        ));
    }
    if crate_fan_in == 0 || crate_fan_out == 0 {
        return Err(format!(
            "architecture dependency counts are empty: {crate_fan_in} crates with fan-in, {crate_fan_out} with fan-out ({architecture})"
        ));
    }
    if architecture_result["edges"].as_array().map(Vec::len) != Some(0) {
        return Err(format!(
            "architecture should have no member wires: {architecture}"
        ));
    }
    let architecture_fit = fit_zoom(architecture_result)?;
    if architecture_fit >= 0.25 {
        return Err(format!(
            "architecture fit zoom {architecture_fit:.3} should be below 0.25"
        ));
    }
    check_container_headers(architecture_result, 0.12)?;
    let architecture_center = workspace_center(architecture_result)?;
    if (architecture_center.0 - module_center.0).abs() > 0.5
        || (architecture_center.1 - module_center.1).abs() > 0.5
    {
        return Err(format!(
            "architecture workspace centre drifted: {architecture_center:?} vs {module_center:?}"
        ));
    }

    send(stdin, &scene_request(5, "package"))?;
    let package = receive(&mut reader)?;
    let package_result = &package["result"];
    if package_result["level"] != "package" {
        return Err(format!("package level: {package}"));
    }
    let package_nodes = package_result["nodes"]
        .as_array()
        .ok_or_else(|| format!("package nodes: {package}"))?;
    let mut has_file = false;
    let mut has_module = false;
    for node in package_nodes {
        match node["kind"].as_str() {
            Some("workspace" | "crate" | "directory" | "file" | "module") => {}
            other => return Err(format!("package leaked node kind {other:?}: {node}")),
        }
        if node["kind"] == "file" {
            has_file = true;
        }
        if node["kind"] == "module" {
            has_module = true;
        }
        if !node["codeLines"].is_null() || !node["codeStartLine"].is_null() {
            return Err(format!("package scene leaked code lines: {node}"));
        }
    }
    if !has_file || !has_module {
        return Err(format!(
            "package should include files and modules: {package}"
        ));
    }
    let package_fit = fit_zoom(package_result)?;
    if !(0.25..=0.55).contains(&package_fit) {
        return Err(format!(
            "package fit zoom {package_fit:.3} is outside the 0.25-0.55 band"
        ));
    }
    check_container_headers(package_result, 0.40)?;
    let package_center = workspace_center(package_result)?;
    if (package_center.0 - module_center.0).abs() > 0.5
        || (package_center.1 - module_center.1).abs() > 0.5
    {
        return Err(format!(
            "package workspace centre drifted: {package_center:?} vs {module_center:?}"
        ));
    }

    send(stdin, &scene_request(6, "code"))?;
    let code = receive(&mut reader)?;
    let code_result = &code["result"];
    if code_result["level"] != "code" {
        return Err(format!("code level: {code}"));
    }
    let code_nodes = code_result["nodes"]
        .as_array()
        .ok_or_else(|| format!("code nodes: {code}"))?;
    let code_ids: std::collections::BTreeSet<String> = code_nodes
        .iter()
        .filter_map(|node| node["id"].as_str().map(str::to_owned))
        .collect();
    if code_ids != module_ids {
        return Err(format!("code node set differs from module: {code}"));
    }
    let code_edges: std::collections::BTreeSet<String> = code_result["edges"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|edge| edge["id"].as_str().map(str::to_owned))
        .collect();
    if code_edges != module_edges {
        return Err(format!("code edge set differs from module: {code}"));
    }
    let code_kinds = [
        "function",
        "method",
        "constructor",
        "struct",
        "enum",
        "trait",
        "union",
        "type_alias",
    ];
    let mut code_node_count = 0usize;
    for node in code_nodes {
        let kind = node["kind"].as_str().unwrap_or("");
        if code_kinds.contains(&kind) {
            let lines = node["codeLines"]
                .as_array()
                .ok_or_else(|| format!("code declaration missing codeLines: {node}"))?;
            if lines.is_empty() || lines.len() > 6 {
                return Err(format!("bad codeLines length: {node}"));
            }
            if lines.iter().any(|line| !line.is_string()) {
                return Err(format!("non-string code line: {node}"));
            }
            let start = node["codeStartLine"]
                .as_u64()
                .ok_or_else(|| format!("code declaration missing codeStartLine: {node}"))?;
            if start < 1 {
                return Err(format!("codeStartLine must be 1-based: {node}"));
            }
            code_node_count += 1;
        } else if !node["codeLines"].is_null() || !node["codeStartLine"].is_null() {
            return Err(format!("non-code node leaked code lines: {node}"));
        }
    }
    if code_node_count == 0 {
        return Err(format!("code scene has no source cards: {code}"));
    }
    check_container_headers(code_result, 1.6)?;
    check_container_headers(&scene["result"], 1.0)?;

    send(stdin, r#"{"jsonrpc":"2.0","id":7,"method":"shutdown"}"#)?;
    let _ = receive(&mut reader)?;
    send(stdin, r#"{"jsonrpc":"2.0","method":"exit"}"#)?;
    Ok(())
}

fn fit_zoom(scene: &Value) -> Result<f64, String> {
    let extent = &scene["extent"];
    let width = extent["w"].as_f64().unwrap_or(0.0);
    let height = extent["h"].as_f64().unwrap_or(0.0);
    if width <= 0.0 || height <= 0.0 {
        return Err(format!("empty extent: {scene}"));
    }
    Ok(((1280.0 - 80.0) / width).min((760.0 - 80.0) / height))
}

fn workspace_center(scene: &Value) -> Result<(f64, f64), String> {
    let workspace = scene["nodes"]
        .as_array()
        .and_then(|nodes| nodes.iter().find(|node| node["kind"] == "workspace"))
        .ok_or_else(|| format!("missing workspace node: {scene}"))?;
    Ok((
        workspace["x"].as_f64().unwrap_or(0.0) + workspace["w"].as_f64().unwrap_or(0.0) / 2.0,
        workspace["y"].as_f64().unwrap_or(0.0) + workspace["h"].as_f64().unwrap_or(0.0) / 2.0,
    ))
}

/// Mirrors the renderer's header conservative metric: 0.62 em mono width,
/// glyph+space+name plus child-count digits, inside `w*zoom - 16`.
fn check_container_headers(scene: &Value, zoom: f64) -> Result<(), String> {
    let nodes = scene["nodes"].as_array().ok_or("nodes missing")?;
    let mut child_counts = std::collections::BTreeMap::<String, usize>::new();
    for node in nodes {
        if let Some(parent) = node["parentId"].as_str() {
            *child_counts.entry(parent.to_owned()).or_default() += 1;
        }
    }
    let min_font = if scene["level"] == "package" {
        11.0
    } else {
        9.0
    };
    let font = (10.0 * zoom.sqrt()).round().clamp(min_font, 13.0);
    let count_font = (font - 1.0).max(9.0);
    for node in nodes {
        let Some(id) = node["id"].as_str() else {
            continue;
        };
        let Some(count) = child_counts.get(id) else {
            continue;
        };
        let kind = node["kind"].as_str().unwrap_or("");
        let glyph = if matches!(kind, "package" | "crate" | "module") {
            2.0
        } else {
            1.0
        };
        let name_chars = node["name"].as_str().unwrap_or("").chars().count() as f64;
        let digits = count.to_string().len() as f64;
        let needed = (name_chars + 1.0 + glyph) * 0.62 * font + digits * 0.62 * count_font + 6.0;
        let available = node["w"].as_f64().unwrap_or(0.0) * zoom - 16.0;
        if needed > available + 0.02 {
            return Err(format!(
                "header {} overflows at zoom {zoom}: needs {needed:.2}, has {available:.2}",
                node["name"]
            ));
        }
    }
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
