# 02 — System architecture

This document defines the runtime components, their boundaries, the data flow through the system, and the repository/build shape. The goal is a design where the semantic model is authoritative, the webview is replaceable, and no single process failure destroys the session.

---

## 1. Architecture at a glance

```
┌──────────────────────────────────────────────────────────────────────────────┐
│                              VS Code window                                  │
│                                                                              │
│  ┌───────────────────────────┐        ┌───────────────────────────────────┐  │
│  │ Extension host (Node/TS)  │        │ Webview (sandboxed Chromium)      │  │
│  │                           │        │                                   │  │
│  │  activation / commands    │  post  │  React shell                      │  │
│  │  views / menus / settings │◀──────▶│  WebGL2 scene renderer            │  │
│  │  CodeLens / hover / chat  │ message│  DOM sidebars (Trace/Diff/AI)     │  │
│  │  editor + selection sync  │        │  workers: hit-test, labels        │  │
│  │  Git / GitHub / auth      │        │  no filesystem, no node APIs      │  │
│  │  LM API / terminal        │        └───────────────────────────────────┘  │
│  └─────────────┬─────────────┘                                               │
│                │ JSON-RPC 2.0 over stdio (Content-Length framing)            │
│  ┌─────────────▼───────────────────────────────────────────────────────────┐  │
│  │ Tessera engine (Rust sidecar)                                          │  │
│  │                                                                        │  │
│  │  workspace discovery ─▶ tree-sitter parse ─▶ symbol/edge extraction    │  │
│  │        │                      │                       │                │  │
│  │        ▼                      ▼                       ▼                │  │
│  │  package graph          language adapters       resolver (imports,     │  │
│  │        │                                              calls, types)    │  │
│  │        └──────────────▶ graph builder ◀────────────────┘                │  │
│  │                              │                                         │  │
│  │                              ▼                                         │  │
│  │                    semantic model + metrics                            │  │
│  │                     │                    │                             │  │
│  │                     ▼                    ▼                             │  │
│  │              layout engine          diff engine                        │  │
│  │                     │                    │                             │  │
│  │                     ▼                    ▼                             │  │
│  │                  redb cache (graph, positions, overlays, revisions)    │  │
│  └─────────────┬──────────────────────────────────────────────────────────┘  │
│                │ optional, read-only                                         │
│  ┌─────────────▼─────────────┐   ┌────────────────────────────────────────┐  │
│  │ Language servers / SCIP   │   │ Git CLI / libgit2 (diff snapshots)     │  │
│  │ rust-analyzer, tsserver,  │   └────────────────────────────────────────┘  │
│  │ pyright, scip-*           │                                               │
│  └───────────────────────────┘                                               │
└──────────────────────────────────────────────────────────────────────────────┘
```

Three processes matter:

1. **Extension host (TypeScript).** Owns VS Code integration, user consent, secrets, editor synchronization, Git/GitHub access, AI provider calls via `vscode.lm`, terminal creation, and the webview bridge. It never parses source or computes layout.
2. **Engine (Rust).** Owns indexing, the semantic graph, metrics, layout, diff computation and the local database. It is a long-lived child process. It has no UI and no network access by default.
3. **Webview (Chromium sandbox).** Owns rendering and direct manipulation. It has no Node APIs, no filesystem, no network. It receives scenes/deltas over the `tessera/webview` channel and sends intents back (`06 §10.2`).

A fourth, optional process group is **language servers/SCIP indexers**, used read-only for semantic enrichment. They are never required for the map to function; precision degrades gracefully.

---

## 2. Why this split

| Alternative | Why not |
|---|---|
| Everything in the extension host (TS) | Tree-sitter + resolution + layout for 1M LOC blocks the extension host; no crash isolation; GC pauses hurt 60 fps |
| Everything in a webview | No filesystem, limited memory, cannot spawn language servers or do heavy CPU work reliably |
| Everything in Rust with a native UI | Not a VS Code extension; loses editor, Git, terminal, auth, LM integration |
| Native Node addon for the engine | ABI coupling to Electron/Node versions across VS Code releases; painful cross-platform packaging |
| WASM-only engine | Convenient, but 2–5× slower for parsing/layout, memory caps, and no process isolation; good fallback for web |
| One process, RPC over HTTP | Port management, firewall prompts, auth; stdio is simpler and lifetime-bound to the extension |

The split gives:

- **Fault isolation.** A parser panic or layout blow-up kills the engine, not VS Code; the extension restarts it and keeps the last scene.
- **CPU isolation.** The engine saturates cores without competing with the UI thread.
- **Language freedom.** Rust for performance; TypeScript for ecosystem APIs.
- **Testability.** The engine is a CLI binary with a stable protocol; it can be tested headlessly without VS Code.

---

## 3. Component responsibilities

### 3.1 Extension host

| Module | Responsibility |
|---|---|
| `activation` | Decide when to start; workspace trust; language detection; sidecar spawn |
| `engineClient` | JSON-RPC transport, request correlation, cancellation, restart/backoff, version handshake |
| `state` | Workspace folders, active canvas, selection, filters, diff context, overlay state |
| `views/mapView` | `WebviewViewProvider` for the sidebar map; `WebviewPanel` for editor-area maps |
| `views/scopesView` | Tree view mirror of packages/modules/constructs for keyboard and screen reader |
| `views/overlaysView` | List/manage explain, walkthrough and diff overlays |
| `views/indexView` | Index status, skipped files, adapter diagnostics |
| `editorSync` | `onDidChangeTextEditorSelection`, visible editors, open/reveal ranges |
| `decorations` | CodeLens, hover, file decorations for diff status (optional) |
| `diffController` | Ref resolution, Git diff, PR fetch, snapshot lifecycle |
| `aiController` | Provider selection, consent, prompt building, streaming, citation validation |
| `agentController` | Terminal profiles, context packs, prompt insertion, session snapshots |
| `mcpHost` | Start/stop `tessera mcp`, expose LM tools, manage config snippets |
| `git` | Git extension API wrapper; fallbacks to `git` CLI for missing capabilities |
| `github` | Auth session, PR metadata, rate-limit handling, caching |
| `storage` | Workspace storage paths, secrets, global state |
| `diagnostics` | Local logs and a user-copied bundle; no analytics channel (`06 §18`) |
| `logging` | Output channel + rolling log file; redaction |
| `i18n` | String bundles (`l10n/`, `strings.ts`); see `06 §2.10` |

### 3.2 Engine (Rust)

| Crate/module | Responsibility |
|---|---|
| `tess-workspace` | File discovery, ignore rules, workspace folder model, package manifests |
| `tess-parse` | Tree-sitter runtime, grammar loading, per-language queries |
| `tess-lang-*` | Language adapters: Rust, TypeScript/JavaScript, Python, Java, Go |
| `tess-resolve` | Import/module resolution, symbol table, call/reference binding |
| `tess-semantic` | LSP/SCIP enrichment providers, precision merging |
| `tess-graph` | Universal node/edge model, graph storage, queries, metrics |
| `tess-layout` | Hierarchy, seeded force layout, incremental updates, LOD scenes |
| `tess-diff` | Snapshot matching, semantic diff classification |
| `tess-store` | `redb` schema, revisions, positions, overlays, migrations |
| `tess-protocol` | JSON-RPC types shared with TS (generated) |
| `tess-cli` | `tessera` binary: index/query/serve/mcp/export/doctor |
| `tess-mcp` | MCP server implementation (stdio, optional localhost) |
| `tess-daemon` | Long-lived stdio server used by the extension |

### 3.3 Webview

| Module | Responsibility |
|---|---|
| `app` | React shell, panels, tabs, command dispatch, theme sync |
| `scene` | WebGL2 renderer: blocks, wires, labels, overlays, minimap |
| `camera` | Pan/zoom/fit/animation, coordinate transforms, history |
| `input` | Hit testing, hover, selection, marquee, keyboard navigation |
| `workers/hit` | R-tree/quadtree spatial index in a worker |
| `workers/labels` | Label placement/collision in a worker |
| `panels/trace` | Source + dependency tree |
| `panels/diff` | Diff sidebar, changed scope tree, before/after coordination |
| `panels/ai` | Read/Edit/Raw overlay document + walkthrough player |
| `protocol` | Typed client for the `tessera/webview` message unions (`06 §10.2`), generated from the same schema |

---

## 4. Process and lifetime model

### 4.1 Startup

1. VS Code activates the extension when a map view or command is invoked, or on folder open when a supported manifest matches one of the `workspaceContains` events in `06 §1` (Cargo.toml, package.json, pyproject.toml, pom.xml, build.gradle, go.mod). Activation is lazy by design: there is no `onStartupFinished` hook, so an empty window never pays for Tessera. A workspace with supported source but no matching manifest activates on first use of the map; `indexOnOpen` only decides whether the engine starts immediately after activation.
2. The extension checks `vscode.workspace.isTrusted`. If false, it registers UI but does not spawn the engine.
3. It resolves the engine binary:
   - Bundled in the VSIX for the current platform (preferred).
   - Configured path (`tessera.engine.path`).
   - Downloaded on first use with a SHA-256 check (fallback for universal VSIX).
4. It spawns the engine with `--stdio --workspace <root> --storage <workspaceStorage>/tessera --log-level <level>`.
5. Handshake: `initialize` carries protocol version, extension version, workspace folders, locale, limits. The engine responds with capabilities, supported languages, engine version, cache status.
6. If a cache exists and matches the workspace fingerprint, the engine loads it and emits `index/ready` with the cached revision. Otherwise it starts indexing.

### 4.2 Steady state

- The engine watches nothing by default; the extension owns `FileSystemWatcher` and forwards `files/changed` batches with debouncing (150 ms). This respects VS Code’s exclude rules and remote file systems.
- The engine re-parses changed files, updates the graph, recomputes metrics for the affected closure, updates layout locally, persists, and emits `graph/delta`.
- The extension forwards deltas to every open webview, filtered by canvas interest.
- UI state (camera, selection, filters) lives in the extension host and webview; only layout positions and graph data live in the engine.

### 4.3 Shutdown and crashes

- On deactivation, the extension sends `shutdown`, waits up to 2 s, then kills the child.
- If the engine exits unexpectedly:
  - The extension marks the map “engine offline,” keeps the last scene interactive (pan/zoom/select cached nodes), disables index-dependent actions.
  - It restarts with exponential backoff (1 s, 2 s, 5 s, 15 s, max 3 attempts) unless the exit was caused by a version mismatch or corrupt cache.
  - Crash logs include the last 200 protocol messages (redacted) and a stack trace.
- The engine writes atomically (temp + rename) so a crash never leaves a half-written database.

### 4.4 Multiple windows / workspaces

- One engine per VS Code window per workspace root set. Multi-root workspaces use one engine with multiple roots so cross-root edges can be represented.
- Two VS Code windows opening the same folder: the first to start owns the lock and is the only writer. The second runs with `--read-only`, serves the persisted graph and positions, and re-indexes in memory on save without persisting anything. It never writes the cache and never asks the first window to act on its behalf.
- A single engine process must not exceed one per window; this keeps lifecycle and memory predictable.

---

## 5. Data flow

### 5.1 Indexing

```
VS Code workspace
  │  folder list, excludes, trust
  ▼
[Extension] ── initialize / index/start ──▶ [Engine]
                                            │
              discover files (ignore crate, .gitignore, settings)
                                            │
              detect packages/adapters (Cargo.toml, package.json, tsconfig, pyproject,
                                          pom.xml/build.gradle, go.mod/go.work)
                                            │
              parse files in parallel (rayon + tree-sitter)
                                            │
              extract definitions, imports, calls, type refs
                                            │
              resolve imports/modules (per-language resolver)
                                            │
              optional LSP/SCIP enrichment (batch, background)
                                            │
              build graph + metrics
                                            │
              compute layout (global first time; incremental after)
                                            │
              persist revision + positions
                                            │
[Extension] ◀── index/progress, graph/snapshot, index/ready ── [Engine]
  │
  ▼
[Webview] ◀── scene for current camera/LOD + deltas
```

### 5.2 A file save

```
onDidSaveTextDocument (or watcher event)
  → debounce 150 ms, batch paths
  → files/changed {changes: FileChange[]}          // path, kind, hash — see 06 §10
  → parse only changed files
  → update symbol table; invalidate dependents
  → re-resolve edges whose evidence intersects changed files
  → recompute metrics for affected nodes
  → local layout relaxation (pinned existing nodes)
  → persist delta + new revision
  → graph/delta notification
  → extension updates state and pushes to webviews
  → webview patches scene, animates changed nodes
```

### 5.3 Opening a canvas

```
webview ready
  → extension sends canvas state (id, camera, filters, selection, layers)
  → webview requests scene(viewport, zoom, canvas)
  → layout/scene  SceneRequest {canvasId, camera, filters, margin}   // 06 §10.1
  → engine returns nodes/edges for the visible region + aggregate boundaries
  → webview builds GPU buffers and renders
  → subsequent pans request scene tiles (debounced) or use a prefetched margin
```

The webview never receives the full graph by default. For small graphs (< 5k nodes), the engine may send a full scene for simplicity; above that, it pages by viewport and LOD.

### 5.4 Diff

```
user picks ref/PR
  → extension resolves SHAs and verifies objects exist
  → engine.diff.compute({base, head, scope})
  → engine loads/creates graph snapshots for both revs
  → matches nodes/edges, classifies added/removed/modified/moved
  → returns diff payload + affected node IDs + hunk evidence
  → extension opens Diff canvas
  → webview requests scene with diff overlay
  → selecting a changed scope requests before/after content
  → extension supplies virtual documents or text excerpts
```

### 5.5 AI overlay

```
user invokes explain/walkthrough
  → extension checks consent + model
  → extension asks engine for context pack (nodes, edges, source excerpts, diff)
  → extension builds prompt (grounded, schema-constrained)
  → vscode.lm / provider streams JSON or Markdown
  → extension validates citations against engine.resolveCitations()
  → valid claims become an overlay; invalid claims are marked unanchored
  → overlay is written to .tessera/docs + .tessera/overlays (optional)
  → webview renders the overlay layer and sidebar
```

### 5.6 Agent dispatch

```
user dispatches agent
  → extension creates session snapshot (graph rev + git HEAD)
  → extension writes context pack + prompt file
  → terminal opens with env + PATH
  → user/agent runs `tessera` CLI or MCP tools
  → agent edits files
  → watcher → incremental index → live diff against snapshot
  → Agent session canvas updates
```

---

## 6. Technology choices

### 6.1 Extension host

| Concern | Choice | Notes |
|---|---|---|
| Language | TypeScript 5.x, strict | Node 20/22 in VS Code |
| Bundler | esbuild | Fast, single `extension.js`; webview separate Vite build |
| Validation | zod | Protocol payloads, settings, AI output |
| RPC | Custom JSON-RPC client over `child_process` | No external runtime dependency |
| Git | VS Code Git extension API + `git` CLI fallback | API lacks some plumbing |
| GitHub | `vscode.authentication` + REST via `fetch` | NoOctokit dependency; ETag cache |
| AI | `vscode.lm` + provider adapters | `fetch` for Anthropic/OpenAI/Ollama |
| Logging | `vscode.LogOutputChannel` + file | Redaction |
| Testing | `@vscode/test-cli` + Vitest | Integration + unit |

### 6.2 Engine

| Concern | Choice | Notes |
|---|---|---|
| Language | Rust 2024, stable | MSRV 1.100 pinned in `rust-toolchain.toml`; edition decision in `docs/adr/0006` |
| Async | Tokio | stdio server, cancellation, timers |
| Parallelism | Rayon | file parsing, graph metrics |
| Parsing | tree-sitter + per-language crates | pinned grammar versions |
| Graph | `petgraph` + custom adjacency indexes | stable IDs, fast neighbor queries |
| Storage | `redb` | pure Rust, ACID, no C dependency; one file per workspace |
| Serialization | `serde` + `bincode` for cache, JSON for protocol | versioned |
| Hashing | `blake3` | content and stable IDs |
| Ignore/globs | `ignore` + `globset` | respects `.gitignore` |
| Search | `nucleo` fuzzy matcher + `memchr`/`regex` | symbol and text search |
| LSP | `lsp-types` + `tower-lsp`/`async-lsp` | optional enrichment |
| SCIP | `prost` + SCIP protobuf definitions | optional importer |
| Git | `gix` (gitoxide) read-only + CLI fallback | avoid libgit2 build complexity |
| CLI | `clap` | `tessera` binary |
| MCP | `rmcp` or minimal JSON-RPC implementation | stdio |
| Logging | `tracing` + rolling file | structured |

### 6.3 Webview

| Concern | Choice | Notes |
|---|---|---|
| UI | React 19 + TypeScript | panels, sidebars, settings |
| State | Zustand or signals | small, predictable |
| Renderer | WebGL2 via PixiJS v8 (or a thin custom renderer) | instanced quads/lines; MSDF text. This is the only place the major version is pinned |
| Layout | engine-side | webview only interpolates |
| Workers | Comlink or raw `postMessage` | hit-test, label placement |
| Styling | CSS modules + VS Code variables | no Tailwind runtime |
| Build | Vite | CSP-friendly, hashed assets |
| Testing | Vitest + Playwright harness | golden screenshots |

**Renderer decision note:** PixiJS is chosen for mature batching, text, and interaction support. If profiling shows overhead at 100k visible elements, the scene layer can drop to a custom instanced WebGL renderer behind the same `SceneRenderer` interface. SVG/DOM is explicitly rejected for the canvas; it is used only for panels and overlays that need accessibility.

### 6.4 Language enrichment

| Language | Base parser | Preferred semantic provider | Fallback |
|---|---|---|---|
| Rust | `tree-sitter-rust` | rust-analyzer LSP, or SCIP index | tree-sitter + `cargo metadata` import resolution |
| TypeScript/JavaScript | `tree-sitter-typescript`, `tree-sitter-javascript` | tsserver LSP, or SCIP index | tsconfig path resolution + syntactic calls |
| Python | `tree-sitter-python` | pyright LSP, or SCIP index | import resolution + syntactic calls |
| Java | `tree-sitter-java` | Eclipse JDT LS (`jdtls`), or SCIP Java | Maven/Gradle source-set and package resolution + syntactic calls |
| Go | `tree-sitter-go` | `gopls`, or SCIP Go | `go.mod`/`go.work` module resolution + syntactic calls |

The engine treats enrichment as a **precision tier**, not a hard dependency. Every edge carries `confidence` and `source` (see semantic model).

---

## 7. Repository layout

A pnpm + Cargo monorepo:

```
tessera/
├── package.json                 # workspace root, scripts
├── pnpm-workspace.yaml
├── rust-toolchain.toml
├── Cargo.toml                   # workspace
├── crates/
│   ├── tess-core/               # shared types, IDs, ranges
│   ├── tess-workspace/          # discovery, packages, ignores
│   ├── tess-parse/              # tree-sitter runtime + queries
│   ├── tess-lang-rust/
│   ├── tess-lang-typescript/    # TS + JS
│   ├── tess-lang-python/
│   ├── tess-lang-java/          # Maven + Gradle, records, sealed types
│   ├── tess-lang-go/            # modules, workspaces, interfaces, tests
│   ├── tess-resolve/            # import/symbol/call resolution
│   ├── tess-semantic/           # LSP/SCIP providers
│   ├── tess-graph/              # nodes, edges, metrics, queries
│   ├── tess-layout/             # force layout, LOD, scenes
│   ├── tess-diff/               # snapshot matching
│   ├── tess-store/              # redb schema/migrations
│   ├── tess-protocol/           # serde types + TS codegen
│   ├── tess-daemon/             # stdio JSON-RPC server
│   ├── tess-cli/                # `tessera` binary
│   └── tess-mcp/                # MCP server
├── packages/
│   ├── extension/               # VS Code extension host
│   │   ├── src/
│   │   ├── l10n/                # bundle.l10n.json (runtime strings)
│   │   └── package.json         # contributes, activationEvents, package.nls.json
│   ├── webview/                 # React + WebGL canvas
│   ├── design/                  # shared components, tokens
│   ├── protocol/                # generated TS bindings + zod schemas
│   └── test-harness/            # Playwright/Vitest harness
├── grammars/                    # pinned tree-sitter grammar sources/queries
├── fixtures/                    # per-language and monorepo fixtures
├── scripts/                     # build, package, download, codegen
├── docs/                        # user docs, architecture, ADRs
└── .github/workflows/           # CI, release, benchmark
```

### 7.1 Protocol codegen

- Rust `tess-protocol` derives `serde` + `schemars` JSON Schema.
- CI generates TypeScript types and zod validators into `packages/protocol`.
- Both sides fail fast on unknown `method`/`type`; `apiVersion` is negotiated at `initialize`.
- `tess-mcp` is a library, not a process: the `tessera mcp` subcommand of `tess-cli` is the binary that exposes it (`05 §23.1`), and `tess-daemon` does not link it.

### 7.2 Engine binary packaging

- Build matrix: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` (musl variants for containers), `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`.
- Each platform VSIX bundles `bin/<target>/tessera-engine[.exe]`.
- macOS binaries are codesigned and notarized; Windows binaries are signed.
- A universal VSIX fallback downloads the correct binary from a versioned CDN with SHA-256 + size checks, into global storage, and verifies a detached signature.
- The extension checks `engine --version` and protocol compatibility at spawn; incompatible engines are replaced or refused with a clear message.

---

## 8. Storage layout

Per-workspace storage (`context.storageUri` or a stable hash under global storage if unavailable):

```
<workspaceStorage>/tessera/
  engine.lock
  index.redb                 # graph revisions, files, nodes, edges, positions
  index.redb.tmp             # atomic write target
  snapshots/                 # diff snapshots (content-addressed, GC'd)
    <sha>/graph.bin
    <sha>/meta.json
  scenes/                    # optional serialized LOD scene cache
  logs/
    engine.log
    extension.log
  session.json               # camera, canvases, filters (extension-owned)
```

Workspace-committed data (optional, user-controlled):

```
<repo>/.tessera/
  config.toml
  layout.json
  docs/...
  overlays/...
  .gitignore
```

Rules:

- The database is never written into the repository by default.
- Snapshots are garbage-collected after 14 days or when the repo grows beyond a configured budget (default 500 MB), keeping the most recent and any pinned.
- `session.json` holds UI state only; deleting it resets the view but not the index.

### 8.1 Schema version and migration

`index.redb` carries a `meta` table, written in the same transaction as the first revision:

```ts
interface StoreMeta {
  schemaVersion: number;     // integer, bumped by any layout or field change
  engineVersion: string;     // semver of the engine that wrote it
  workspaceFingerprint: string;
  createdRevision: Revision;
}
```

On open:

| Condition | Behavior |
|---|---|
| `schemaVersion === current` | Open normally. |
| `schemaVersion < current` | Run ordered, forward-only migrations in one transaction, then open. A migration failure quarantines the file and rebuilds from source. |
| `schemaVersion > current` | Quarantine (rename to `index.redb.stale-<ts>`), rebuild from source, log a warning; never attempt to read a newer schema. |
| Engine major differs | Same as `>` — the newer engine owns its schema. |

Bump policy: additive tables or fields are a **minor** bump; any change to an existing field's meaning, or a removal, is a **major** bump that permits a rebuild. Migrations are tested against a fixture database from the previous schema version, and `tessera doctor` reports `meta.schemaVersion` and `meta.engineVersion`. Deleting the cache is always safe: it is derived data, never a source of truth.

---

## 9. Multi-root, remote and web

### 9.1 Multi-root

- One engine, `workspaceFolders: Uri[]`.
- Each root gets a `workspace` node and its own package clusters; cross-root edges are allowed only when a language resolver can prove them (e.g., TS path mapping across roots).
- The map shows roots as sibling containers; the breadcrumb starts with the root name.
- Diff and AI scopes can span roots if the VCS root is common; otherwise scoped per root.

### 9.2 Remote (SSH, WSL, Containers)

- `extensionKind: ["workspace"]` means the extension and engine run on the remote host; the webview runs in the local UI process and communicates through VS Code’s tunnel.
- The engine binary must match the remote platform. Platform-specific VSIX installation handles this automatically.
- GitHub auth and AI calls happen in the extension host (remote) or UI, depending on the API; secrets are stored via `context.secrets` on the appropriate side.
- File watching uses the remote FS watcher; debounce is higher (300 ms) and batches are larger.

### 9.3 Web

- v1 does not support `vscode.dev`/github.dev as a first-class target.
- A limited web build can use a WASM engine if the workspace is local (`FileSystemProvider` with all capabilities) and the repo is small; the UI and protocol are identical.
- If unsupported, the extension shows a clear “Tessera requires a desktop or remote workspace” message rather than failing silently.

---

## 10. Decision records and ledger

Decision IDs (`D1`–`D10`) are local to this table and stable. Canonical, longer-form records live in [`docs/adr/`](../../docs/adr/README.md); a row links its record where one exists.

| ID | Decision | Status | Implemented in | Record |
|---|---|---|---|---|
| D1 | Rust sidecar over a Node native addon | Accepted | §1–§4, 06 §8 | [ADR-0002](../../docs/adr/0002-rust-sidecar-and-webgl-webview.md) |
| D2 | Tree-sitter base + LSP/SCIP precision tiers | Accepted | 03 §3.3, §6.7 | |
| D3 | Sidecar-owned `redb`, no SQLite in Node | Accepted | §8 | |
| D4 | WebGL2 renderer, not SVG/DOM | Accepted | §6.3, 04 §8 | [ADR-0002](../../docs/adr/0002-rust-sidecar-and-webgl-webview.md) |
| D5 | PixiJS behind the `SceneRenderer` interface | Accepted | §6.3 | [ADR-0002](../../docs/adr/0002-rust-sidecar-and-webgl-webview.md) |
| D6 | Layout in Rust, incremental, pinned positions | Accepted | 04 §4–§5 | |
| D7 | AI overlays as files + validated anchors | Accepted | 05 §16–§17 | [ADR-0003](../../docs/adr/0003-derived-graph-is-ground-truth.md) |
| D8 | MCP + CLI as the agent contract | Accepted | 05 §22–§23 | |
| D9 | Platform-specific VSIX + signed binaries | Accepted | §4.1, 06 §20 | |
| D10 | No telemetry in v1; code never leaves the machine | Accepted | 06 §18 | |

### 10.1 Decisions ledger

Every decision that was once open and is now settled, with the record that settles it and the section that implements it. `07 §14` lists only what is still open; a decision recorded here must not reappear there.

| Was | Decision | Settled by | Implemented in |
|---|---|---|---|
| O1 | Custom Rust force layout, deterministic and incremental | D6 | 04 §4–§5 |
| O2 | Tree-sitter base, on-demand LSP, optional SCIP | D2 | 03 §3.3, §6.7 |
| O3 | Both distribution paths: bundled platform VSIX, download fallback | D9 | §4.1, 06 §20 |
| O4 | PixiJS behind `SceneRenderer`, interface allows a swap | D4, D5 | §6.3, 04 §8.1 |
| O5 | Overlays in workspace `.tessera/` (opt-in), global cache for transient state | D7 | 05 §17, 06 §7.1 |
| O6 | AI default `vscode-lm`, Ollama as the local option | §6.4, 05 §12.1 | `tessera.ai.provider` (08 §E) |
| O12 | Multi-window: read-only second engine, lock-serialized writes | §4.4 | §4.4 |

Changing a row here means a new ADR and a new row; the table is append-mostly, and an old value is never left behind in a footnote.

---

## 11. Failure modes and degradation

| Failure | Behavior |
|---|---|
| Engine binary missing/incompatible | UI loads, map shows install/repair action; no crash |
| Tree-sitter grammar fails to load | That language is disabled; other adapters continue |
| Parse error in a file | File becomes an opaque node with range + error badge; edges from it are dropped |
| LSP unavailable | Edges fall back to syntactic confidence; UI shows a precision badge |
| Layout non-convergence | Fallback to hierarchy/grid layout; log diagnostics; user can re-arrange |
| Database corrupt | Move aside, rebuild from source; positions reset with a warning |
| Webview crashes | Recreate panel, request fresh scene; selection restored from extension state |
| Git missing | Working-tree/commit diff disabled; map works |
| GitHub auth/rate limit | PR diff disabled with actionable message; local refs still work |
| AI provider down | Overlay actions fail cleanly; cached overlays remain readable |
| Out of memory | Engine evicts scene caches/snapshots; if still over budget, index in reduced mode (fewer edge kinds) and notify |

---

## 12. Why the map stays trustworthy

Three mechanisms enforce the product invariant:

1. **The graph is append-only from parsers.** There is no public API to create a node or edge manually. The only writers are adapters, resolvers and enrichment providers. AI output goes to a separate overlay store.
2. **Every edge carries evidence.** A reference edge must have a source range and a resolver source; aggregated edges are explicitly typed as aggregates and are recomputed, never stored as facts.
3. **Every render is a projection.** The webview cannot invent a block; it renders `GraphScene` payloads. If an ID is missing from the graph, it cannot be drawn. AI anchors are validated before they become interactive.

This is the architectural embodiment of “derived, not authored; inference layered on top.”
