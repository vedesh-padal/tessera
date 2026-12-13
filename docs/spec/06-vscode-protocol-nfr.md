# 06 — VS Code integration, protocol and non-functional requirements

This document specifies how the product plugs into VS Code, the contract between the extension and the Rust engine, and the quality attributes the build must meet.

---

# Part A — VS Code integration

## 1. Extension manifest

```jsonc
{
  "name": "tessera",
  "displayName": "Tessera — Spatial Code Map",
  "description": "A live map of your codebase's real constructs and references.",
  "version": "0.1.0",
  "publisher": "vedesh-padal",
  "repository": { "type": "git", "url": "https://github.com/vedesh-padal/tessera" },
  "engines": { "vscode": "^1.96.0" },
  "main": "./dist/extension.js",
  "extensionKind": ["workspace"],
  "capabilities": {
    "virtualWorkspaces": false,
    "untrustedWorkspaces": { "supported": "limited", "description": "The map is disabled until the workspace is trusted." }
  },
  "activationEvents": [
    "onView:tessera.map",
    "onView:tessera.scopes",
    "onCommand:tessera.openMap",
    "onCommand:tessera.traceSelection",
    "workspaceContains:**/Cargo.toml",
    "workspaceContains:**/package.json",
    "workspaceContains:**/pyproject.toml",
    "workspaceContains:**/pom.xml",
    "workspaceContains:**/build.gradle*",
    "workspaceContains:**/go.mod"
  ],
  "contributes": {
    "viewsContainers": {
      "activitybar": [
        { "id": "tessera", "title": "Tessera", "icon": "media/tessera.svg" }
      ]
    },
    "views": {
      "tessera": [
        { "id": "tessera.map", "name": "Map", "type": "webview" },
        { "id": "tessera.scopes", "name": "Scopes" },
        { "id": "tessera.overlays", "name": "Overlays" },
        { "id": "tessera.index", "name": "Index" }
      ]
    },
    "commands": [],
    "menus": {},
    "keybindings": [],
    "configuration": {},
    "terminal": { "profiles": [] },
    "walkthroughs": [],
    "customEditors": []
  }
}
```

- Stable APIs only; no proposed API unless an optional feature is gated (e.g., a newer LM tool API).
- `extensionKind: ["workspace"]` so indexing runs on the remote host in SSH/WSL/containers.
- `untrustedWorkspaces: limited`: commands and views load, but the engine does not start; the map shows a trust prompt.
- Activation is lazy. The `workspaceContains` events are cheap hints; they do not start the engine until a command/view needs it.

## 2. Contributions

### 2.1 Views

| View | Type | Purpose |
|---|---|---|
| `tessera.map` | Webview view | Sidebar map; can be dragged to the editor area |
| `tessera.scopes` | Tree view | Keyboard/screen-reader mirror of packages/modules/constructs |
| `tessera.overlays` | Tree view | Explain, walkthrough, diff overlays; open/delete/refresh |
| `tessera.index` | Tree view | Status, languages, skipped files, unresolved references, re-index actions |

A webview **editor panel** (`WebviewPanel`) is created for large maps, diff canvases, and traces; the sidebar view is a compact entry point. Both use the same webview bundle and protocol.

### 2.2 Commands

Full list in [08-appendix.md](08-appendix.md). Contribution categories:

- Map: open, close, fit, arrange, export, toggle filters/layers.
- Selection: focus, trace, isolate, blast radius, copy reference.
- Diff: working tree, commit, range, PR, agent session.
- AI: explain, walkthrough, diff narrative, choose model, cancel.
- Agent: dispatch, open terminal, copy MCP config, start session.
- Index: rebuild, re-index changed, clear cache, show diagnostics.
- Diagnostics: doctor, show logs, copy protocol trace.

Commands are declared in `package.json` with `enablement` context keys:

```
tessera.hasWorkspace
tessera.isIndexed
tessera.hasSelection
tessera.isDiff
tessera.isTrusted
tessera.aiAvailable
```

### 2.3 Menus

| Menu | Items |
|---|---|
| `explorer/context` | Show in Tessera, Trace, Explain |
| `editor/context` | Show in Tessera, Trace Callers, Blast Radius, Explain This |
| `editor/title` | Map icon (when active file is indexed) |
| `scm/title` | Review Changes on Map |
| `scm/resourceState/context` | Show File on Map |
| `git/commitContext` (if available) | Open Commit on Map |
| `view/title` (map) | Refresh, Filters, Layers, Arrange, More |
| `commandPalette` | All commands with `when` clauses |

### 2.4 Keybindings

Defaults are listed in [08-appendix.md](08-appendix.md). Rules:

- Do not shadow common VS Code bindings globally; map-scoped commands use `when: "tessera.mapFocus"`.
- `Ctrl/Cmd+Shift+M` opens the map (avoid conflict with the Problems panel: use `Ctrl/Cmd+Alt+M` if taken in a user’s keymap; the extension detects conflicts and suggests an alternative).
- All map keys are also available via the command palette.

### 2.5 Configuration

Settings are namespaced `tessera.*` with JSON schema descriptions and enums. Full table in [08-appendix.md](08-appendix.md).

- Settings that affect indexing are marked `scope: "window"` or `"resource"` appropriately.
- Changing language/exclude settings prompts “Re-index now?” rather than silently rebuilding.
- Secrets (API keys, GitHub token) use `context.secrets`, never settings.
- Machine-specific paths (`tessera.engine.path`) are `machine` scope.

### 2.6 Terminal profiles

```jsonc
"terminal": {
  "profiles": [
    {
      "id": "tessera.claude",
      "title": "Tessera Agent (Claude Code)",
      "icon": "sparkle",
      "path": "${command:tessera.agentShellPath}",
      "args": ["--profile", "claude"]
    },
    {
      "id": "tessera.codex",
      "title": "Tessera Agent (Codex)",
      "icon": "terminal",
      "path": "${command:tessera.agentShellPath}",
      "args": ["--profile", "codex"]
    }
  ]
}
```

- The wrapper `tessera agent-shell` sets `TESSERA_*`, prepends the CLI to `PATH`, and execs the configured agent.
- If the agent binary is missing, the wrapper prints an install hint and exits non-zero; it does not install anything.

### 2.7 Walkthroughs

`contributes.walkthroughs` provides a 6-step onboarding:

1. Open the map.
2. Read the architecture.
3. Inspect and trace.
4. Review a diff.
5. Generate an explanation.
6. Dispatch an agent.

Each step has a Markdown body and a completion event (command executed or view opened). Media uses local SVG/GIFs shipped with the extension, not remote URLs.

### 2.8 Chat participant and LM tools

- `vscode.chat.createChatParticipant("tessera.chat", handler)` registers `@tessera`.
- Commands: `/explain`, `/trace`, `/blast`, `/diff`, `/map`.
- The participant calls the same engine methods and returns citations as `vscode.ChatResponseReferencePart`/`Location` where possible.
- `vscode.lm.registerTool` registers read-only map tools (see §05). If the API is unavailable, the feature is hidden, not broken.
- The participant never has write access to the graph; overlays are written only through explicit commands.

### 2.9 Custom editors

- `tessera.canvas` custom editor for `.tessera/canvas.json` (optional v1.1): opens a saved canvas.
- `tessera.layout` custom editor for `.tessera/layout.json` (read/write positions) if the user wants to commit a layout.
- No custom editor for normal source files; the real editor remains the editing surface.

### 2.10 Localization

v1 ships English only, but every user-visible string is externalized from the first commit. Retrofitting is a mechanical diff across hundreds of call sites and every sentence that was built by concatenation.

- **Extension**: `package.nls.json` for manifest strings (command titles, view names, setting descriptions) and `l10n/bundle.l10n.json` with `vscode.l10n.t()` for runtime strings. Never concatenate sentence fragments; use named placeholders.
- **Webview**: one typed `strings.ts` per package (`packages/webview/src/i18n/strings.ts`). Components import keys, not literals. A lint rule rejects JSX text nodes and `aria-label` literals outside the bundle.
- **Engine**: emits codes and structured `data`, never user-facing prose. The copy table in §12.1 is localized by the extension, so the engine ships no sentences.
- **Formatting**: numbers, dates and durations use `Intl` with the VS Code locale; the hand-written formats in `09 §2.3` are the English rendering of those rules, not a second implementation.
- **Agent-facing text** (prompts, context packs) is English-only and explicitly labelled as such; it is machine input, not UI copy.
- The locale arrives in `initialize` (`03 §9.4`) so the engine can format diagnostics consistently, but it does not translate them.

---

## 3. Activation and lifecycle

### 3.1 Activation sequence

```
activate(context):
  register commands, views, providers, chat, tools (cheap)
  create output channel + status bar item ("Tessera: idle")
  if workspace trusted and indexOnOpen:
      schedule engineStart() after 500 ms idle
  else:
      leave engine stopped

engineStart():
  resolve workspace roots + language hints
  locate engine binary (bundled/config/download)
  spawn engine --stdio
  initialize handshake
  if cache valid: load and emit ready
  else: index/start
  attach file watchers
  restore session (canvases, camera, selection)
```

- Activation must complete in < 100 ms before engine start; no synchronous filesystem scans.
- Engine start is cancellable; if the user opens a map immediately, show a skeleton and progress.
- On `workspace.onDidChangeWorkspaceFolders`, add/remove roots and trigger an incremental index; do not restart the engine unless the root set becomes empty.

### 3.2 Deactivation

- Cancel in-flight AI requests.
- Close agent sessions (keep files).
- Send `shutdown`, wait 2 s, kill.
- Flush session state (camera, canvases, selection).
- Dispose watchers, terminals? Do not dispose user terminals.

### 3.3 Workspace trust

- Untrusted: engine not started; no parsing; map shows a trust explanation and a “Trust Workspace” button that calls `workbench.trust.manage`.
- Limited trust after granting: index starts; AI/agent features remain disabled until the user explicitly enables them.
- `tessera.allowUntrustedIndexing` is intentionally not offered.

### 3.4 Multi-root changes

- Add root: index only the new root; merge into the graph; preserve positions.
- Remove root: remove its nodes; keep tombstones.
- Rename/reorder roots: update IDs; positions preserved by UID.

---

## 4. Editor synchronization

### 4.1 Editor → map

- `window.onDidChangeTextEditorSelection` (debounced 80 ms):
  - Ask the engine `graph/nodeAt(file, position)`.
  - If a node is found and “Follow editor” is on, select it on the active map canvas.
  - Do not steal focus from the editor; the map highlights without scrolling the editor.
- `window.onDidChangeActiveTextEditor`:
  - Prefetch the file’s node and neighbors.
  - Update the map’s breadcrumb only if follow mode is on.
- `workspace.onDidOpenTextDocument` / `onDidCloseTextDocument`: update the “open files” layer (optional highlight).
- Cursor inside a local variable (not a node): select the containing function/method, with a subtle “containing scope” state.

### 4.2 Map → editor

- Double-click / `Enter`: open the source file at `range.start`, with the range selected, `preview: false` for explicit navigation, `preview: true` for peek.
- “Open to the side”: `ViewColumn.Beside`.
- “Peek”: `vscode.window.showTextDocument` in a peek view is not directly supported for arbitrary ranges; use `vscode.commands.executeCommand("editor.action.peekLocations", uri, position, locations, "peek")` or a custom peek webview.
- If the file is outside the workspace (external package), show a read-only virtual document and a “source not indexed” notice.
- Reveal uses `TextEditorRevealType.InCenterIfOutsideViewport`; never scroll if the range is already visible.

### 4.3 CodeLens

For supported files, provide a CodeLens above each top-level function/method/type:

```
2 callers · 5 refs · 3 deps   |   Show on map   |   Trace
```

- Computed from the cached graph for the visible ranges only; never triggers a full index.
- Lenses are hidden for files > 5,000 lines unless the user opts in.
- `tessera.editor.codeLens` default `true`; `minFanIn` default 0.
- Clicking “Show on map” opens/focuses the map, selects the node, and fits it.
- Clicking “Trace” opens the Trace panel.

### 4.4 Hover

- Disabled by default (`tessera.editor.hover = false`) to avoid competing with language servers.
- When enabled, appends a compact section to the language hover: kind, signature, caller/dependency counts, “Trace” link.
- Never replaces the language server’s hover; it augments via a `HoverProvider` with low priority or a command.

### 4.5 File decorations

- Optional (`tessera.editor.decorations`): explorer badges for files with changes relative to a selected diff, or with unresolved references.
- Uses `FileDecorationProvider`; no color-only semantics.

### 4.6 Virtual documents

- Scheme `tessera-diff:` for before/after content; `tessera-source:` for external read-only source.
- `TextDocumentContentProvider` serves content from the engine; documents are read-only.
- URIs embed the snapshot ID + path, validated against the engine; no path traversal.
- Documents are closed when the diff canvas closes; a small LRU cache avoids re-fetching.

---

## 5. Git and GitHub

### 5.1 Git

- Discover repositories via the built-in Git extension (`vscode.git`), API version 1.
- Use `repository.state.HEAD`, `repository.state.workingTreeChanges`, `repository.diffBetween` where available.
- Fallback to `git` CLI in the workspace root for plumbing (`rev-parse`, `merge-base`, `ls-tree`, `cat-file`, `diff`).
- Never run `git` commands with user-controlled strings interpolated into a shell; use `execFile` with an argument array.
- Respect `git.enabled`, `git.path`, `git.autofetch`; do not trigger network fetches without consent.
- Submodules and LFS are surfaced as diagnostics, not silently followed.

### 5.2 GitHub auth

- `vscode.authentication.getSession("github", ["repo"], { createIfNone: false })` first; only prompt when the user explicitly opens a PR diff.
- Support GitHub Enterprise via `tessera.github.apiBaseUrl`; the auth provider may be `github-enterprise`.
- Cache tokens only in VS Code’s secret storage; never log them.
- API calls use `fetch` with `Authorization: Bearer`, `Accept: application/vnd.github+json`, `X-GitHub-Api-Version`.
- Handle rate limits and secondary limits with backoff and a clear message; do not retry aggressively.
- Scopes: `repo` for private repos; public PRs could work with no auth, but rate limits are low. The UI explains why auth is requested.

### 5.3 PR without a local clone

- v1 requires a local clone whose remote matches the PR repo.
- If no match, offer: clone to a temporary workspace (with confirmation), or open the PR on GitHub.
- Never index a remote repository by downloading a tarball without explicit consent.

---

## 6. Multi-root, remote and web

### 6.1 Multi-root

- One engine, multiple roots, unified graph.
- Root nodes are siblings at Architecture; the breadcrumb starts with the root name.
- Diff context is per repository; a workspace with two repos shows two diff entries.
- Settings can be resource-scoped per root for languages/excludes.

### 6.2 Remote

- `extensionKind: workspace` runs the extension + engine on the remote.
- The webview runs in the local UI; messages tunnel through VS Code.
- The engine binary is selected for the remote OS/arch; platform-specific VSIX installs the right one.
- File watching respects remote latency; debounce 300 ms; batch up to 500 paths.
- AI calls via `vscode.lm` run wherever the API is available (usually the UI side); direct provider `fetch` runs in the extension host (remote). The spec allows either; the provider abstraction reports where it runs.
- Terminal profiles run on the remote; the agent binary must be installed there.

### 6.3 Web

- `vscode.dev` / `github.dev`: v1 shows an unsupported message with an explanation. The extension manifest declares `virtualWorkspaces: false`.
- A future WASM engine can support small local workspaces; the protocol and UI are unchanged, but parsing/layout run in a worker. This is not a v1 deliverable.

---

## 7. Storage, state and logging

### 7.1 Storage

| Data | Location | Lifetime |
|---|---|---|
| Index DB, snapshots, engine logs | `context.storageUri` (workspace) | Until cleared |
| Store schema version | `meta` table inside `index.redb` (`02 §8.1`) | With the cache |
| UI session (canvases, camera, filters) | `context.workspaceState` + `session.json` | Workspace |
| Global settings, model prefs | `context.globalState` | Global |
| Secrets (API keys, tokens) | `context.secrets` | Global |
| Overlays/docs | Workspace `.tessera/` (optional) | Repo |
| Agent session packs | `workspaceStorage/tessera/agent/<id>` | 7 days |

- If `storageUri` is undefined (virtual workspaces), the extension disables indexing and explains why.
- Storage is per workspace folder set; moving a repo keeps its cache only if the path hash matches (documented).

### 7.2 State to restore

- Open canvases and their kind/root IDs.
- Camera per canvas (x, y, zoom, level).
- Selection per canvas.
- Filters/layers per canvas.
- Diff context (base/head labels; refs are re-resolved, not assumed).
- AI overlay open/scroll position.
- Trace panel size/dock and focused node.
- Last active map panel vs sidebar.

State is written debounced (500 ms) and on deactivate; it never blocks the UI.

### 7.3 Logging

- Output channel `Tessera` with levels: error, warn, info, debug, trace.
- Engine logs streamed over protocol and written to `logs/engine.log` with rotation (5 MB × 3).
- Redaction: tokens, API keys, absolute home paths, source lines (unless debug “log source” is explicitly enabled).
- “Copy diagnostics” produces a redacted bundle: versions, OS, adapter status, last 200 protocol messages (payload sizes and method names, not bodies), crash stack.
- A protocol trace can be enabled for support; it is off by default and warns about source content.

### 7.4 Persistence formats

Three files, three owners. None of them is a second source of truth for the graph.

| File | Owner | Versioned | Written by |
|---|---|---|---|
| `session.json` (workspace storage) | Extension | No — unknown state is dropped, not migrated | Extension on hide/deactivate, debounced 500 ms |
| `.tessera/canvas.json` (repo, optional) | Engine, validated | Yes — `apiVersion: 1` | `canvas/save` only |
| `.tessera/layout.json` (repo, optional) | Engine, validated | Yes — `apiVersion: 1` | `layout/positions` export only |

```ts
interface SavedCanvasFile {
  apiVersion: 1;
  canvases: CanvasSummary[];        // 03 §9.4
}

interface SavedLayoutFile {
  apiVersion: 1;
  layoutVersion: number;
  hash: string;                     // quantized hash (04 §4.2)
  positions: { id: NodeId; x: number; y: number; pinned: boolean }[];
}
```

- Positions live in `index.redb`. The committed layout file is an **export**: importing it is an explicit command, and it never overrides persisted positions silently.
- `session.json` is unversioned on purpose: losing it must never block the map, so a parse failure resets the view and logs once.
- A committed file with an unknown `apiVersion` is read-only: the extension shows “written by a newer Tessera” and offers no writes.
- These files are the only repo-committed state besides overlays; secrets, tokens and source never appear in them.

---

# Part B — Engine protocol

## 8. Transport

- JSON-RPC 2.0 over the child process’s stdin/stdout.
- LSP-style framing:

```
Content-Length: <byte-length>\r\n
\r\n
<UTF-8 JSON>
```

- stderr is used for logs, never protocol data.
- One request/response per ID; notifications have no ID.
- Max frame size 64 MB; larger payloads are paged.
- The extension enforces a per-request timeout (default 30 s; index start 5 s to acknowledge, progress via notifications).

### 8.1 Local socket transport

The extension↔engine link is always stdio. CLI and MCP processes reach a *running* engine over a local endpoint instead of starting their own.

| Platform | Endpoint |
|---|---|
| Linux | `$XDG_RUNTIME_DIR/tessera/<12-hex>.sock` |
| macOS | `$TMPDIR/tessera/<12-hex>.sock` (per-user temp dir) |
| Windows | `\\.\pipe\tessera-<12-hex>` (named pipe, no filesystem path) |

- `<12-hex>` is derived from the workspace-path hash: short and stable. The path is deliberately **not** under `workspaceStorage` — `sun_path` is 104–108 bytes and a storage path overflows it on macOS.
- The parent directory is created `0700`; on Unix the socket is `0600`. The endpoint is per-user by construction.
- The engine writes a 32-byte random token to `<runtime>/tessera/<12-hex>.token`, `0600`. `initialize` must carry it as `auth`; a wrong or missing token returns `-32009` and closes the connection.
- Framing, method names and error codes are identical to stdio (§8, §10, §12). One connection per client.
- A `--read-only` engine accepts read methods and rejects `overlay/write`, `canvas/save`, `layout/recompute` and `layout/positions` with `-32010`.
- The endpoint is removed on clean shutdown, and by the next engine start if the file is stale and nothing is listening. A crashed engine leaves a stale endpoint at worst; a failed connect means “no engine”.
- If no endpoint exists, the CLI starts a short-lived engine and loads the cache (`05 §22`); it never spawns a long-lived daemon implicitly.
- No TCP listener, no external bind, no anonymous access. A same-user process can connect only by reading the `0600` token.

`InitializeParams` carries `auth?: string` for this endpoint (`03 §9.4`).

```ts
interface InitializeParams {   // extended field, see 03 §9.4 for the full shape
  auth?: string;               // socket token; absent on stdio
}
```

Decision record: `docs/adr/0004-local-socket-transport.md`.

## 9. Lifecycle

```
extension → initialize {protocolVersion, clientInfo, workspaceFolders, capabilities, settings}
engine    → result {protocolVersion, engineVersion, capabilities, languages, cache}
extension → initialized (notification)
extension → index/start {mode: "auto"|"full"|"changed"}
engine    → index/progress* → index/ready | index/error
...
extension → shutdown
engine    → result {}
extension → exit
```

- `initialize` must be the first request. Any other request before it returns error `-32002`.
- Version mismatch: if the major protocol differs, the engine refuses and the extension prompts to update/repair.
- Capabilities are feature flags: `layout.incremental`, `diff.semantic`, `scip`, `lsp`, `mcp`, `export.svg`, `overlays`.

## 10. Methods

Method names are `namespace/verb`, slash-separated, with lower camelCase after the slash when multi-word (`graph/node`, `graph/blastRadius`, `layout/scene`). Notifications use the same namespace. No dots, no per-document aliases.

| Method | Params | Result | Notes |
|---|---|---|---|
| `initialize` | `InitializeParams` | `InitializeResult` | Handshake |
| `initialized` | — | — | Notification |
| `shutdown` | — | `{}` | Graceful stop |
| `exit` | — | — | Notification; process exits |
| `health` | — | `{status, revision, memory, uptime}` | Liveness |
| `index/start` | `{mode}` | `{jobId}` | Async; progress notifications |
| `index/cancel` | `{jobId}` | `{cancelled}` | |
| `index/status` | — | `IndexStatus` | Stage, counts, errors |
| `files/changed` | `{changes: FileChange[]}` | `{accepted, revision?}` | Debounced by extension |
| `graph/snapshot` | `{revision?, page?, pageSize?}` | `GraphSnapshotPage` | Paged |
| `graph/page` | `{revision, cursor, kind}` | `Page` | Nodes or edges |
| `graph/node` | `{id, revision?}` | `CodeNode` | |
| `graph/nodeAt` | `{file, position, revision?}` | `CodeNode \| null` | Editor sync |
| `graph/neighbors` | `{id, direction, kinds?, depth?, limit?}` | `NeighborResult` | Bounded |
| `graph/search` | `{query, kinds?, language?, limit?}` | `SearchResult` | Fuzzy |
| `graph/blastRadius` | `{id, depth, includeTests?}` | `BlastResult` | Incoming closure |
| `graph/path` | `{from, to, kinds?, maxDepth?}` | `{path}` | |
| `graph/nodeSource` | `{id, contextLines?}` | `{file, range, text}` | Cap 200 lines |
| `layout/scene` | `SceneRequest` | `GraphScene` | Viewport + LOD |
| `layout/recompute` | `{canvasId, roots, mode}` | `{jobId}` | Arrange map |
| `layout/positions` | `{canvasId}` | `{positions}` | Export/debug |
| `layout/pin` | `{canvasId, id, pinned, x?, y?}` | `{}` | Manual layout |
| `canvas/list` | — | `CanvasSummary[]` | |
| `canvas/save` | `{canvas}` | `{id}` | |
| `canvas/delete` | `{id}` | `{}` | |
| `diff/compute` | `DiffRequest` | `GraphDiff` | |
| `diff/excerpt` | `{snapshotId, path, range}` | `{text}` | Before/after |
| `context/pack` | `ContextRequest` | `AiContextPack` | AI/agent |
| `citation/resolve` | `{anchors, revision}` | `ResolvedAnchor[]` | Validation |
| `overlay/list` | `{kind?}` | `OverlaySummary[]` | |
| `overlay/read` | `{path}` | `{content, format}` | Workspace-relative |
| `overlay/write` | `{path, content, kind}` | `{written}` | Validates first |
| `overlay/validate` | `{content, kind}` | `ValidationResult` | |
| `export/scene` | `{canvasId, format, scale?}` | `{path}` | PNG/SVG/JSON |
| `log/setLevel` | `{level}` | `{}` | |

### 10.1 Request types used above

`InitializeParams`, `InitializeResult`, `FileChange`, `SceneRequest`, `IndexStatus`, `GraphSnapshotPage`, `Page`, `NeighborResult`, `SearchResult`, `BlastResult`, `CanvasSummary`, `DiffRequest`, `ResolvedAnchor`, `ValidationResult` and `OverlaySummary` are defined once in `03 §9.4`. This document does not restate them.

### 10.2 Webview channel

The extension ↔ webview link is a second, separate protocol. It carries no graph facts of its own: it delivers scenes, deltas and state from the extension, and returns camera, selection and user intents. It is **not** a passthrough to the engine — the webview never speaks the engine protocol and never sees credentials, paths outside `GraphScene`, or source text.

```ts
type WebviewToExtension =
  | { type: "ready"; webviewProtocolVersion: 1 }
  | { type: "scene/request"; request: SceneRequest }
  | { type: "camera/changed"; canvasId: string; camera: CameraState }
  | { type: "select"; canvasId: string; id: NodeId | null; additive?: boolean }
  | { type: "intent/open"; id: NodeId; side: "head" | "base" }
  | { type: "overlay/request"; kind: OverlayKind; scope: NodeId[] }
  | { type: "search"; query: string; limit?: number }
  | { type: "canvas/command"; canvasId: string; command: "close" | "pin" | "fit" | "arrange" };

type ExtensionToWebview =
  | { type: "init"; canvas: CanvasContext; theme: ThemeSnapshot }
  | { type: "scene"; scene: GraphScene }
  | { type: "scene/patch"; delta: GraphDelta; moved: NodeId[] }
  | { type: "diff/state"; states: Record<NodeId, DiffState> }
  | { type: "overlay/pin"; pins: OverlayAnchorState[] }
  | { type: "theme/changed"; theme: ThemeSnapshot }
  | { type: "index/progress"; status: IndexStatus }
  | { type: "error"; code: string; message: string; recoverable: boolean };
```

Rules:

- **One union per direction.** The extension drops any message outside `WebviewToExtension`; the webview drops anything outside `ExtensionToWebview`. Unknown `type` values are logged once and ignored, never forwarded.
- **Versioning.** `webviewProtocolVersion` is a compile-time constant injected into the webview HTML. `ready` must be the first webview message. A mismatch recreates the panel rather than attempting a partial handshake.
- **No source bodies.** The only source text a message may carry is `scene.codeLines` at Code LOD (`03 §9.2`). `intent/open` names a node and a side; the extension opens the real editor at that range.
- **Size.** Messages are capped at 16 MB. Above that, the extension pages the scene by viewport (`06 §13`); it never truncates a message silently.
- **Errors.** `error` uses the same user-facing copy table as engine errors (§12); `recoverable: false` disables the surface and offers a reload.
- **Codegen.** Both unions are generated from the same schema as the engine protocol (`02 §7.1`), so a field renamed on one side fails the build.

Types are defined once in `03 §9.4`.

## 11. Notifications

| Notification | Payload | Meaning |
|---|---|---|
| `index/progress` | `{jobId, stage, current, total, message?}` | Progress |
| `index/ready` | `{revision, stats, cached}` | Index usable |
| `index/error` | `{jobId, code, message, details}` | Fatal or partial failure |
| `graph/delta` | `GraphDelta` (below) | Incremental update |
| `graph/stale` | `{reason, revision}` | Graph still usable but behind |
| `layout/progress` | `{jobId, current, total}` | Layout job |
| `log` | `{level, message, fields}` | Engine log line |
| `engine/status` | `{state: "starting"|"ready"|"degraded"|"stopping"}` | Health |

`graph/delta` carries IDs and summaries only; the webview requests the affected scene tiles after receiving it. This keeps a single edit cheap.

```ts
interface GraphDelta {
  baseRevision: Revision;
  revision: Revision;
  nodesAdded: NodeId[];
  nodesRemoved: NodeId[];
  nodesChanged: NodeId[];
  edgesAdded: EdgeId[];
  edgesRemoved: EdgeId[];
  changedFiles: string[];      // workspace-relative POSIX paths
}
```

These are the only identifiers named `nodesAdded` / `edgesAdded` in the protocol; the diff *counts* are `stats.nodesAddedCount` and `stats.edgesAddedCount` in `GraphDiff` (`05 §6`).

## 12. Errors

| Code | Name | Meaning |
|---|---|---|
| `-32700` | Parse error | Invalid JSON |
| `-32600` | Invalid request | Malformed JSON-RPC |
| `-32601` | Method not found | Unknown method |
| `-32602` | Invalid params | Schema validation failed |
| `-32603` | Internal error | Bug/crash |
| `-32000` | Index not ready | Retry after `index/ready` |
| `-32001` | Node not found | Stale/unknown ID |
| `-32002` | Not initialized | Handshake missing |
| `-32003` | Cancelled | Request cancelled |
| `-32004` | Unsupported | Capability missing |
| `-32005` | Workspace untrusted | Trust required |
| `-32006` | Version mismatch | Protocol incompatible |
| `-32007` | Resource limit | Too large; reduce scope |
| `-32008` | Snapshot missing | Diff ref not indexed |
| `-32009` | Auth failed | Missing or wrong socket token |
| `-32010` | Read-only engine | Write method on a `--read-only` instance |

Errors include `data: {retryable, details, revision}`. The extension maps them to user-facing messages; it never shows a raw stack trace by default.

### 12.1 User-facing copy

Every error the user can see gets one row. The copy names what still works and one recovery action (`09 §2.3`). The webview `error` message and the CLI reuse this table; no surface invents its own sentence.

| Code | Title | Body | Action |
|---|---|---|---|
| `-32000` | Index not ready | The map is still building. Your code is unchanged. | Retry, or watch progress |
| `-32001` | Not found | That construct is no longer in the graph — the revision changed. | Refresh the map |
| `-32002` | Not connected | Tessera's engine did not finish starting. | Show logs · Restart engine |
| `-32003` | Cancelled | The request was cancelled. Nothing was changed. | — |
| `-32004` | Not supported | This build cannot do that (missing capability). | Show diagnostics |
| `-32005` | Workspace not trusted | Tessera does not read source until the workspace is trusted. | Trust workspace |
| `-32006` | Version mismatch | The engine and extension versions do not match. | Update / repair |
| `-32007` | Too much at once | The request was larger than the engine accepts. | Narrow the scope |
| `-32008` | Diff not available | That revision is not indexed yet. | Index that revision |
| `-32009` | Not authorised | The local engine rejected this client. | Restart engine |
| `-32010` | Read-only | Another window owns the index, so this one is read-only. | Close the other window |
| `-32602` | Invalid request | Tessera sent something the engine did not understand. This is a bug. | Copy diagnostics |
| `-32603` | Internal error | Something failed inside the engine. The map may be incomplete. | Copy diagnostics · Restart engine |

Rules: no error blames the user; no error shows a stack trace by default; every row has exactly one primary action.

## 13. Cancellation, backpressure and pagination

- `$/cancelRequest {id}` cancels a request; the engine returns `-32003` if it has not completed.
- Scene requests are coalesced: the extension keeps only the latest pending `layout/scene` per panel.
- Graph snapshots are paged (default 5,000 nodes / 10,000 edges); the extension requests pages only when needed (export, full-graph analysis).
- `graph/delta` bursts are batched by the extension (50 ms) before forwarding to the webview.
- `files/changed` batches are capped at 2,000 changes, sorted by path and deduplicated by path (last change wins for the same path). A larger batch is rejected with `-32007`; the extension then switches to `index/start` with mode `changed`, which walks the watcher queue instead of sending individual paths.
- The engine applies backpressure by rejecting `files/changed` with `-32007` if more than 10k paths are pending; the extension then triggers a full index.

## 14. Protocol security

- The extension↔engine link is stdio only. CLI/MCP reach a running engine through the per-user local socket in §8.1 (token required); there is no TCP listener for either link.
- The engine validates every path against the workspace roots (canonicalized) and rejects `..`, symlink escapes, and absolute paths outside roots.
- The engine never executes repository code. `cargo metadata` may execute a build script? It does not; `--no-deps` and manifest parsing only. Language servers, if enabled, run separately with their own trust model.
- JSON depth/size limits prevent memory bombs; regexes are linear-time (Rust `regex`, no backtracking).
- The protocol trace never logs source bodies by default.

---

# Part C — Non-functional requirements

## 15. Performance

| Scenario | Target (p95) | Hard limit |
|---|---|---|
| Extension activation before engine | < 100 ms | 250 ms |
| Cold index, 1M LOC, 8 cores | < 90 s | 180 s |
| Warm start from cache | < 2 s | 5 s |
| Incremental index after one save | < 250 ms | 800 ms |
| Map first meaningful scene | < 1.5 s after index | 3 s |
| Scene build, 10k nodes | < 250 ms | 500 ms |
| Pan/zoom frame, 50k visible | < 16.6 ms | 33 ms |
| Hover hit test | < 2 ms | 8 ms |
| Trace panel open | < 300 ms | 800 ms |
| Diff compute, 1,000 files | < 10 s | 30 s |
| AI context pack build | < 500 ms | 2 s |
| Overlay validation | < 100 ms | 500 ms |
| Engine memory, 1M LOC | < 1.5 GB | 3 GB |
| Webview memory, 50k nodes | < 500 MB | 1 GB |
| Idle CPU | < 1% | 3% |

Measurement: reference repos (ripgrep, a TypeScript monorepo, a Python service, a multi-module Maven/Gradle repo, a Go module with interfaces/tests), 8-core/16 GB laptop, integrated GPU. CI publishes a benchmark dashboard.

**End-to-end first run.** The rows above are per-stage; this is the composed budget a user actually feels. It is the only end-to-end timing number in the spec.

| From folder open to… | Warm cache | Cold, 1M LOC |
|---|---|---|
| Activity-bar status shows "Tessera: indexing" | 500 ms after the map opens (`06 §3.1`) | 500 ms after the map opens |
| First interactive scene | ≤ 4 s | ≤ 95 s |

Composition: activation < 100 ms + warm start < 2 s + first scene < 1.5 s ≈ 3.6 s warm; activation + cold index < 90 s + first scene < 1.5 s ≈ 91.6 s cold. A skeleton, not a blank panel, is shown for the whole cold window.

## 16. Reliability

- No single point of failure: engine crash keeps the UI; webview crash recreates it; AI failure keeps the map.
- All persistence is atomic; corrupt cache is quarantined and rebuilt.
- Every long operation is cancellable.
- Indexing is idempotent and resumable; a crash mid-index leaves the previous revision intact.
- Watchers handle rename storms, editor temp files, and lock files without re-indexing the world.
- A broken grammar/adapter cannot take down other languages.
- Errors are actionable: what failed, what still works, what to do next (§12.1).

## 17. Security threat model

| Threat | Mitigation |
|---|---|
| Malicious repo content (XSS in comments/names) | All text rendered as text/SVG-safe; Markdown sanitized; no `innerHTML` with model data; CSP |
| Prompt injection in source comments | System prompt treats source as untrusted data; no tool execution from model output; citations validated; writes require user action |
| Path traversal via overlay/CLI/MCP | Canonicalize + root containment; reject `..`, symlinks, absolute paths outside roots |
| Command injection | `execFile` with argument arrays; never shell interpolation; agent wrapper uses explicit args |
| Malicious language server | Opt-in; runs with VS Code’s trust; no automatic spawn from repo config; process limits |
| Supply chain (engine binary) | Signed releases, SHA-256 + signature verification, HTTPS only, pinned versions |
| Localhost MCP exposure | Bind 127.0.0.1, random token, origin checks, read-only default |
| Secrets leakage | `context.secrets`, redaction in logs, no tokens in prompts, consent UI |
| AI data exfiltration | Explicit consent, bounded context, local Ollama option, “show what will be sent” |
| Denial of service via huge files/graphs | Size caps, streaming, pagination, resource limits, cancellation |

Additional rules:

- The extension does not auto-run repository scripts, build commands, `make`, `npm install`, or tests.
- `cargo metadata` runs with no network and no build scripts.
- Symlinks are followed only within the workspace; cycles are detected.
- `.gitignore`/excludes are respected to avoid indexing secrets and generated blobs.
- The webview cannot navigate, open external URLs, or load remote resources.

## 18. Privacy and data flows

**v1 ships no telemetry.** There is no endpoint, no collector, no queue and no opt-in toggle. Nothing about a user's code, workspace, machine or usage leaves the machine.

- The performance counters in §15 and `04 §12.3` are **local**: a dev HUD behind `tessera.debug.stats`, a diagnostics bundle the user copies explicitly, and the CI benchmark dashboard that runs on synthetic repos. None of them is a product telemetry channel.
- `Copy Diagnostics` is the only export path. It is user-initiated, redacted (§7.3), and shows its contents before writing.
- If telemetry is ever added, it requires a new ADR, a settings row, a documented event schema and a privacy statement — not a quiet counter. `docs/adr/0003` and decision D10 in `02 §10` are the current record.
- The privacy statement in the Marketplace listing must match this section, and the table below, word for word on the question of data leaving the machine.

| Action | Data leaving the machine | Control |
|---|---|---|
| Index/map | None | Default |
| Git diff | None (local git) | Default |
| GitHub PR metadata | Repo/PR IDs, auth token to GitHub | Explicit action |
| AI via `vscode.lm` | Prompt/context to the model provider | Consent + VS Code entitlements |
| AI via Anthropic/OpenAI | Prompt/context to provider | Consent + user key |
| AI via Ollama | None (localhost) | Default local |
| Agent terminal | Whatever the agent sends | User-initiated; agent’s own policy |
| Marketplace | Standard install telemetry | Microsoft policy, not Tessera |

- Logs are local; a diagnostics bundle is created only on user action.
- Source code is never used to train models by the extension; provider terms govern.
- The extension collects **no** analytics, counters or usage data. There is no queue to inspect because there is nothing to queue (§17).

## 19. Accessibility

- WCAG 2.2 AA target for all DOM surfaces.
- Canvas has an ARIA mirror (tree/grid) with the same visible nodes, selection and diff state.
- Keyboard-only path for every action; no drag-only operation.
- Focus order is spatial and stable; focus ring visible in all themes.
- Screen reader announcements for selection, diff counts, index progress, AI completion.
- Reduced motion respected; camera transitions instant.
- High contrast: patterns + icons, not color alone.
- Text scaling up to 200% without clipping; sidebars reflow.
- Captions/transcripts for any onboarding media.
- No flashing content; no auto-playing walkthrough.

## 20. Compatibility

| Dimension | Support |
|---|---|
| VS Code | Latest stable + previous 2 minor versions; `^1.96.0` baseline |
| OS | Windows 10/11 x64/arm64; macOS 12+ x64/arm64; Linux glibc 2.28+ x64/arm64; musl for containers |
| Remote | SSH, WSL, Dev Containers (workspace extension) |
| Web | Unsupported in v1 (clear message) |
| Multi-root | Supported |
| Workspace trust | Required |
| Locale | English v1; all strings externalized for i18n |
| Git | 2.30+; GitHub.com and Enterprise |
| Languages | Rust, TypeScript, JavaScript, Python; Java 17+ (Maven 3.8+/Gradle 7.5+ sources); Go 1.18+ (modules, workspaces) |
| Build tools | Read manifests only; never execute Maven/Gradle/Go build or Cargo build scripts during indexing |
| Node (extension host) | VS Code’s bundled Node 20/22 |
| Rust (engine) | Prebuilt; no user toolchain required |
| Fonts | VS Code UI/editor fonts; fallbacks bundled for MSDF |

## 21. Observability

- Structured logs with correlation IDs for index jobs, diff jobs, AI requests.
- Counters: index duration by stage, node/edge counts, cache hit rate, scene build time, frame p95, engine restarts, AI latency/tokens, overlay validation failures.
- Health endpoint (`health`) for the extension status bar and diagnostics.
- A “Doctor” report includes engine version, protocol version, grammar versions, adapter health, Git version, remote kind, disk space, cache size.
- No source content in logs/counters by default.

## 22. Testing strategy

### 22.1 Unit

- Rust: parsers, resolvers, IDs, diff matcher, layout determinism, store migrations, protocol serialization.
- TypeScript: activation, settings, Git ref resolution, PR URL parsing, prompt building, citation rendering, message validation.

### 22.2 Golden

- Per-language fixture repos with expected graph exports (sorted, ID-independent comparison by qualified name).
- Layout hash snapshots per fixture.
- Diff fixtures with expected classifications.
- Overlay fixtures with expected validation results.

### 22.3 Integration

- `@vscode/test-cli` (Electron) for commands, views, webview messaging, terminal creation, Git, auth mocks.
- A headless webview harness (Playwright) loads the built webview with a mock bridge for rendering, interaction, keyboard, themes and screenshots.
- Remote simulation: run the extension host against a temp workspace; verify path handling and binary selection.
- Multi-root fixture: two folders, cross-root imports, one diff entry per repo.

### 22.4 Performance

- Synthetic repos at 10k, 100k, 500k, 1M LOC; measure index, memory, scene build, frame time.
- Soak test: 8 hours of edits, watcher events, diffs, AI overlays; no leaks, no drift.
- Large diff: 5,000 files, 50k nodes; UI responsive.

### 22.5 Security

- Fuzz protocol JSON, overlay JSON, Markdown, PR URLs, paths.
- XSS corpus in code names/comments/docs rendered at Code LOD and in overlays.
- Path traversal corpus for CLI/MCP/overlay writes.
- CSP verification; no remote resource loads.
- Secret redaction tests.

### 22.6 Release gates

- All unit/golden/integration tests pass on Windows/macOS/Linux.
- Benchmarks within 20% of budget.
- Accessibility audit (axe + manual keyboard/screen reader).
- Security review sign-off.
- Marketplace packaging check on each platform.
- No P0/P1 bugs open; P2 triaged.

## 23. Packaging and release

- `vsce package --target <platform>` produces one VSIX per platform; a universal VSIX is also published for download fallback.
- The engine binary is included under `bin/<target>/`; licenses and notices are bundled.
- macOS: hardened runtime, codesigned, notarized; Windows: Authenticode; Linux: checksums.
- The extension verifies the engine’s version and checksum at spawn.
- Release channels: stable, pre-release (VS Code pre-release flag), insiders.
- Auto-update is handled by VS Code; the engine updates with the extension. A runtime-downloaded engine is version-pinned to the extension and verified.
- Rollback: publish the previous version; the engine cache is backward-compatible or rebuilt.
- Marketplace assets: icon, README, changelog, screenshots (light/dark), demo GIF under 10 MB.

---

## 24. Integration acceptance tests

1. Activate via the activity bar; engine starts once; no duplicate processes.
2. Untrusted workspace: no engine, trust prompt, no parsing.
3. Remote SSH: engine runs remotely, webview renders locally, paths are correct.
4. Multi-root: both roots appear; cross-root edges only when resolved; diff entries per repo.
5. Editor cursor selects the map node; double-click selects the editor range; no focus fights.
6. CodeLens counts match Trace for the same node.
7. PR diff works with a mocked GitHub API and missing local refs (offers fetch).
8. Protocol version mismatch produces a repair prompt, not a crash.
9. Engine kill → UI banner → restart → state restored.
10. No secrets, source or absolute paths in logs or diagnostics bundles.
