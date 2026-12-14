//! The JSON-RPC dispatcher. It is generic over a reader/writer pair so the
//! handshake can be tested without spawning a process; the binary wires it to
//! stdio.

use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;
use std::time::Instant;

use serde_json::{Value, json};
use tess_graph::Graph;
use tess_layout::Positions;
use tess_protocol::{
    CacheState, FrameError, HealthResult, Id, Incoming, IndexMode, IndexProgress, IndexReady,
    IndexStartParams, IndexStartResult, InitializeParams, InitializeResult, OutgoingNotification,
    PROTOCOL_VERSION, RpcError, SceneLevel, SceneRequest, ShutdownResult, code, decode, read_frame,
    write_frame,
};

const CANVAS_ID: &str = "canvas_root";
const INITIAL_REVISION: u64 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    New,
    Initialized,
    ShuttingDown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum JobState {
    Idle,
    Indexing { job_id: String },
    Ready { job_id: String },
}

/// The indexed graph and its layout; only present after `index/ready`.
struct SceneSource {
    graph: Graph,
    layouts: BTreeMap<SceneLevel, Positions>,
    code: tess_layout::CodeMap,
    canvas_id: String,
    revision: u64,
}

struct PendingIndex {
    job_id: String,
    root: PathBuf,
}

struct Engine {
    state: State,
    exit_requested: bool,
    started: Instant,
    workspace_uri: Option<String>,
    scene: Option<SceneSource>,
    revision: Option<u64>,
    job: JobState,
    pending_index: Option<PendingIndex>,
    next_job: u64,
}

impl Engine {
    fn new() -> Self {
        Self {
            state: State::New,
            exit_requested: false,
            started: Instant::now(),
            workspace_uri: None,
            scene: None,
            revision: None,
            job: JobState::Idle,
            pending_index: None,
            next_job: 0,
        }
    }

    fn handle(&mut self, body: &[u8]) -> Option<tess_protocol::Response> {
        match decode(body) {
            Err(error) => Some(tess_protocol::Response::error(Id::Null, error)),
            Ok(Incoming::Notification(notification)) => {
                self.notification(&notification.method);
                None
            }
            Ok(Incoming::Request(request)) => Some(self.request(request)),
        }
    }

    fn notification(&mut self, method: &str) {
        // `initialized` acknowledges the handshake; the state is already set.
        if method == "exit" {
            self.exit_requested = true;
        }
    }

    fn request(&mut self, request: tess_protocol::Request) -> tess_protocol::Response {
        // LSP models this lifecycle: a request after `shutdown` is InvalidRequest.
        // -32002 would be wrong here, because the handshake did succeed.
        if self.state == State::ShuttingDown {
            return tess_protocol::Response::error(
                request.id,
                RpcError::new(code::INVALID_REQUEST, "engine is shutting down"),
            );
        }

        if request.method == "initialize" {
            if self.state != State::New {
                return tess_protocol::Response::error(
                    request.id,
                    RpcError::new(code::INVALID_REQUEST, "already initialized"),
                );
            }
            return self.initialize(request);
        }

        if self.state == State::New {
            return tess_protocol::Response::error(
                request.id,
                RpcError::new(code::NOT_INITIALIZED, "initialize before any other request"),
            );
        }

        match request.method.as_str() {
            "health" => tess_protocol::Response::result(
                request.id,
                json!(HealthResult {
                    status: "ok".to_owned(),
                    revision: self.revision,
                    memory: 0,
                    uptime: self.started.elapsed().as_millis() as u64,
                }),
            ),
            "shutdown" => {
                self.state = State::ShuttingDown;
                tess_protocol::Response::result(request.id, json!(ShutdownResult {}))
            }
            "index/start" => self.index_start(request),
            "layout/scene" => self.layout_scene(request),
            _ => tess_protocol::Response::error(
                request.id,
                RpcError::new(code::METHOD_NOT_FOUND, "unknown method"),
            ),
        }
    }

    fn initialize(&mut self, request: tess_protocol::Request) -> tess_protocol::Response {
        let params: InitializeParams = match serde_json::from_value(request.params) {
            Ok(params) => params,
            Err(error) => {
                return tess_protocol::Response::error(
                    request.id,
                    RpcError::new(code::INVALID_PARAMS, error.to_string()),
                );
            }
        };

        if params.protocol_version != PROTOCOL_VERSION {
            return tess_protocol::Response::error(
                request.id,
                RpcError::new(
                    code::VERSION_MISMATCH,
                    format!(
                        "engine speaks protocol {PROTOCOL_VERSION}, client sent {}",
                        params.protocol_version
                    ),
                ),
            );
        }

        self.workspace_uri = params
            .workspace_folders
            .first()
            .map(|folder| folder.uri.clone());
        self.state = State::Initialized;
        tess_protocol::Response::result(
            request.id,
            json!(InitializeResult {
                protocol_version: PROTOCOL_VERSION,
                engine_version: env!("CARGO_PKG_VERSION").to_owned(),
                capabilities: Vec::new(),
                languages: Vec::new(),
                cache: CacheState {
                    state: "cold".to_owned(),
                    revision: None,
                },
            }),
        )
    }

    fn index_start(&mut self, request: tess_protocol::Request) -> tess_protocol::Response {
        let missing_mode = request.params.is_null()
            || request
                .params
                .as_object()
                .is_some_and(|object| object.is_empty());
        let params: IndexStartParams = if missing_mode {
            IndexStartParams {
                mode: IndexMode::Auto,
            }
        } else {
            match serde_json::from_value(request.params) {
                Ok(params) => params,
                Err(error) => {
                    return tess_protocol::Response::error(
                        request.id,
                        RpcError::new(code::INVALID_PARAMS, error.to_string()),
                    );
                }
            }
        };
        // shortcut: no watchers, incremental re-index or multi-root; all modes
        // run one full workspace index, and a second start is a no-op. Upgrade
        // when file watching and `files/changed` land.
        let _ = params.mode;

        if let JobState::Indexing { job_id } | JobState::Ready { job_id } = &self.job {
            return tess_protocol::Response::result(
                request.id,
                json!(IndexStartResult {
                    job_id: job_id.clone(),
                }),
            );
        }

        let Some(uri) = &self.workspace_uri else {
            return tess_protocol::Response::error(
                request.id,
                RpcError::new(
                    code::INVALID_PARAMS,
                    "index/start needs a workspace folder from initialize",
                ),
            );
        };
        let root = match tess_workspace::root_from_uri(uri)
            .and_then(|path| tess_workspace::canonical_root(&path))
        {
            Ok(root) => root,
            Err(error) => {
                return tess_protocol::Response::error(
                    request.id,
                    RpcError::new(code::INVALID_PARAMS, error.to_string()),
                );
            }
        };

        self.next_job += 1;
        let job_id = format!("idx_{}", self.next_job);
        self.job = JobState::Indexing {
            job_id: job_id.clone(),
        };
        self.pending_index = Some(PendingIndex {
            job_id: job_id.clone(),
            root,
        });
        tess_protocol::Response::result(request.id, json!(IndexStartResult { job_id }))
    }

    /// Runs the job registered by `index/start`, writing notifications in order.
    ///
    /// `serve` writes the `index/start` reply before calling this, so the
    /// client receives `{jobId}` first, then `index/progress`*, then
    /// `index/ready`.
    fn run_pending_index<W: Write>(&mut self, output: &mut W) -> io::Result<()> {
        let Some(pending) = self.pending_index.take() else {
            return Ok(());
        };
        let job_id = pending.job_id.clone();
        let mut emit = |progress: IndexProgress| -> io::Result<()> {
            let params = serde_json::to_value(progress)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            write_notification(output, "index/progress", params)
        };

        match crate::indexer::index_workspace(&pending.root, &job_id, &mut emit) {
            Ok(result) => {
                let revision = INITIAL_REVISION;
                self.scene = Some(SceneSource {
                    graph: result.graph,
                    layouts: result.layouts,
                    code: result.code,
                    canvas_id: CANVAS_ID.to_owned(),
                    revision,
                });
                self.revision = Some(revision);
                self.job = JobState::Ready {
                    job_id: job_id.clone(),
                };
                let ready = IndexReady {
                    revision,
                    stats: result.stats,
                    cached: false,
                };
                let params = serde_json::to_value(ready)
                    .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
                write_notification(output, "index/ready", params)
            }
            Err(error) => {
                self.job = JobState::Idle;
                let params = json!({
                    "jobId": job_id,
                    "code": "index_failed",
                    "message": error.to_string(),
                    "details": {},
                });
                write_notification(output, "index/error", params)
            }
        }
    }
}

fn write_notification<W: Write>(writer: &mut W, method: &str, params: Value) -> io::Result<()> {
    let notification = OutgoingNotification::new(method, params);
    let encoded = serde_json::to_vec(&notification)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    write_frame(writer, &encoded)
}

/// Serves the handshake until `exit`, EOF, or a framing error.
pub fn serve<R: BufRead, W: Write>(mut input: R, mut output: W) -> io::Result<()> {
    let mut engine = Engine::new();
    loop {
        let body = match read_frame(&mut input) {
            Ok(Some(body)) => body,
            Ok(None) => return Ok(()),
            Err(error) => return Err(frame_error(error)),
        };

        if let Some(response) = engine.handle(&body) {
            let encoded = serde_json::to_vec(&response)
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
            write_frame(&mut output, &encoded)?;
        }
        engine.run_pending_index(&mut output)?;

        if engine.exit_requested {
            return Ok(());
        }
    }
}

impl Engine {
    fn layout_scene(&mut self, request: tess_protocol::Request) -> tess_protocol::Response {
        let Some(scene) = &self.scene else {
            return tess_protocol::Response::error(
                request.id,
                RpcError::new(code::INDEX_NOT_READY, "index not ready"),
            );
        };

        let params: SceneRequest = match serde_json::from_value(request.params) {
            Ok(params) => params,
            Err(error) => {
                return tess_protocol::Response::error(
                    request.id,
                    RpcError::new(code::INVALID_PARAMS, error.to_string()),
                );
            }
        };

        if params.canvas_id != scene.canvas_id {
            return tess_protocol::Response::error(
                request.id,
                RpcError::new(code::INVALID_PARAMS, "unknown canvas"),
            );
        }

        let level = params.level.unwrap_or(SceneLevel::Module);
        let Some(positions) = scene.layouts.get(&level) else {
            return tess_protocol::Response::error(
                request.id,
                RpcError::new(code::INVALID_PARAMS, format!("unknown level {level:?}")),
            );
        };
        match tess_layout::build_scene_with_code(
            &scene.graph,
            positions,
            scene.revision,
            &scene.canvas_id,
            &params,
            &scene.code,
        ) {
            Ok(scene) => tess_protocol::Response::result(request.id, json!(scene)),
            Err(_) => tess_protocol::Response::error(
                request.id,
                RpcError::new(code::INTERNAL_ERROR, "scene build failed"),
            ),
        }
    }
}

fn frame_error(error: FrameError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::io::Cursor;

    fn initialize(id: i64, version: u32) -> String {
        format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"initialize","params":{{"protocolVersion":{version},"clientInfo":{{"name":"test","version":"0.0.0"}},"workspaceFolders":[],"capabilities":{{"webview":true,"lm":false,"git":true}},"settings":{{}}}}}}"#
        )
    }

    fn initialize_at(id: i64, root: &std::path::Path) -> String {
        let uri = format!("file://{}", root.display());
        json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "initialize",
            "params": {
                "protocolVersion": PROTOCOL_VERSION,
                "clientInfo": { "name": "test", "version": "0.0.0" },
                "workspaceFolders": [{ "name": "fixture", "uri": uri }],
                "capabilities": { "webview": true, "lm": false, "git": true },
                "settings": {}
            }
        })
        .to_string()
    }

    fn request(id: i64, method: &str) -> String {
        format!(r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}"}}"#)
    }

    fn notification(method: &str) -> String {
        format!(r#"{{"jsonrpc":"2.0","method":"{method}"}}"#)
    }

    /// Feeds raw message bodies through `serve` and returns the reply bodies.
    fn run(messages: &[String]) -> Vec<Value> {
        let mut input = Vec::new();
        for message in messages {
            tess_protocol::write_frame(&mut input, message.as_bytes()).unwrap();
        }

        let mut output = Vec::new();
        serve(Cursor::new(input), &mut output).unwrap();

        let mut reader = Cursor::new(output);
        let mut replies = Vec::new();
        while let Some(body) = tess_protocol::read_frame(&mut reader).unwrap() {
            replies.push(serde_json::from_slice(&body).unwrap());
        }
        replies
    }

    fn error_code(reply: &Value) -> i64 {
        reply["error"]["code"].as_i64().unwrap()
    }

    #[test]
    fn initialize_replies_with_protocol_one() {
        let replies = run(&[initialize(1, PROTOCOL_VERSION)]);

        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0]["result"]["protocolVersion"], PROTOCOL_VERSION);
        assert_eq!(
            replies[0]["result"]["engineVersion"],
            env!("CARGO_PKG_VERSION")
        );
        assert_eq!(replies[0]["result"]["cache"]["state"], "cold");
        assert!(replies[0]["result"]["cache"]["revision"].is_null());
    }

    #[test]
    fn a_request_before_initialize_is_not_initialized() {
        let replies = run(&[request(1, "health")]);

        assert_eq!(error_code(&replies[0]), i64::from(code::NOT_INITIALIZED));
    }

    #[test]
    fn an_unknown_method_after_initialize_is_method_not_found() {
        let replies = run(&[initialize(1, PROTOCOL_VERSION), request(2, "graph/nope")]);

        assert_eq!(error_code(&replies[1]), i64::from(code::METHOD_NOT_FOUND));
    }

    #[test]
    fn a_version_mismatch_is_refused_and_does_not_initialize() {
        let replies = run(&[initialize(1, 2), request(2, "health")]);

        assert_eq!(error_code(&replies[0]), i64::from(code::VERSION_MISMATCH));
        assert_eq!(error_code(&replies[1]), i64::from(code::NOT_INITIALIZED));
    }

    #[test]
    fn a_request_after_shutdown_is_invalid_request() {
        let replies = run(&[
            initialize(1, PROTOCOL_VERSION),
            request(2, "shutdown"),
            request(3, "health"),
        ]);

        assert!(replies[1]["result"].is_object());
        assert_eq!(error_code(&replies[2]), i64::from(code::INVALID_REQUEST));
    }

    #[test]
    fn exit_stops_serving_without_replying() {
        let replies = run(&[
            initialize(1, PROTOCOL_VERSION),
            request(2, "shutdown"),
            notification("exit"),
            request(3, "health"),
        ]);

        assert_eq!(replies.len(), 2, "exit produces no reply and ends the loop");
    }

    #[test]
    fn initialized_notification_before_initialize_is_ignored() {
        let replies = run(&[notification("initialized"), request(1, "health")]);

        assert_eq!(replies.len(), 1);
        assert_eq!(error_code(&replies[0]), i64::from(code::NOT_INITIALIZED));
    }

    #[test]
    fn layout_scene_before_index_ready_is_index_not_ready() {
        let scene = r#"{"jsonrpc":"2.0","id":2,"method":"layout/scene","params":{"canvasId":"canvas_root","level":"module","filters":{"kinds":null,"edgeKinds":[],"visibility":"all","languages":[],"tests":true,"external":true,"diff":"all","heatmap":"none"}}}"#;
        let replies = run(&[initialize(1, PROTOCOL_VERSION), scene.to_owned()]);

        assert_eq!(error_code(&replies[1]), i64::from(code::INDEX_NOT_READY));
        assert_eq!(replies[1]["error"]["code"], -32000);
    }

    #[test]
    fn index_start_without_a_workspace_folder_is_invalid_params() {
        let replies = run(&[
            initialize(1, PROTOCOL_VERSION),
            r#"{"jsonrpc":"2.0","id":2,"method":"index/start","params":{"mode":"auto"}}"#
                .to_owned(),
        ]);

        assert_eq!(error_code(&replies[1]), i64::from(code::INVALID_PARAMS));
    }

    #[test]
    fn a_second_index_start_is_a_no_op_and_notifications_follow_the_reply_in_order() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/rust-small")
            .canonicalize()
            .unwrap();
        let replies = run(&[
            initialize_at(1, &root),
            r#"{"jsonrpc":"2.0","id":2,"method":"index/start","params":{"mode":"auto"}}"#
                .to_owned(),
            r#"{"jsonrpc":"2.0","id":3,"method":"index/start","params":{"mode":"auto"}}"#
                .to_owned(),
            request(4, "health"),
        ]);

        assert_eq!(replies[0]["id"], 1);
        assert_eq!(replies[1]["id"], 2);
        let first_job = replies[1]["result"]["jobId"].as_str().unwrap().to_owned();
        assert_eq!(first_job, "idx_1");

        let ready_positions: Vec<usize> = replies
            .iter()
            .enumerate()
            .filter(|(_, reply)| reply["method"] == "index/ready")
            .map(|(index, _)| index)
            .collect();
        assert_eq!(ready_positions.len(), 1, "a second start must not re-index");
        let ready_at = ready_positions[0];

        let progress: Vec<&Value> = replies
            .iter()
            .filter(|reply| reply["method"] == "index/progress")
            .collect();
        assert!(!progress.is_empty());
        let mut stages: Vec<&str> = progress
            .iter()
            .map(|reply| reply["params"]["stage"].as_str().unwrap())
            .collect();
        let expected_order = ["discover", "parse", "layout"];
        let mut last = 0;
        for stage in stages.drain(..) {
            let position = expected_order
                .iter()
                .position(|expected| *expected == stage)
                .unwrap();
            assert!(position >= last, "progress stage went backwards: {stage}");
            last = position;
        }
        assert!(
            ready_at > 1,
            "index/ready must come after the index/start reply"
        );
        let first_progress = replies
            .iter()
            .position(|reply| reply["method"] == "index/progress")
            .unwrap();
        assert!(
            first_progress > 1,
            "index/progress must come after the index/start reply"
        );
        assert!(
            progress
                .iter()
                .all(|reply| reply["params"]["jobId"] == first_job.as_str())
        );
        assert_eq!(replies[ready_at]["params"]["revision"], 1);
        assert_eq!(replies[ready_at]["params"]["stats"]["nodes"], 39);
        assert_eq!(replies[ready_at]["params"]["stats"]["edges"], 72);
        assert_eq!(replies[ready_at]["params"]["cached"], false);

        let second = replies
            .iter()
            .find(|reply| reply["id"] == 3)
            .expect("second index/start reply");
        assert_eq!(second["result"]["jobId"], first_job);
        let health = replies
            .iter()
            .find(|reply| reply["id"] == 4)
            .expect("health reply");
        assert_eq!(health["result"]["revision"], 1);

        let after_ready: Vec<&Value> = replies
            .iter()
            .skip(ready_at + 1)
            .filter(|reply| reply["method"].is_string())
            .collect();
        assert!(
            after_ready.is_empty(),
            "second start must not emit notifications: {after_ready:?}"
        );
    }
}
