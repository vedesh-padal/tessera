# 08 — Appendix

Reference payloads, settings, commands, keybindings, protocol examples, glossary and source notes.

This appendix is non-normative. Wire shapes are defined once in `03 §9.4`; settings and commands here are the normative tables for their own surfaces.

---

## A. Example scene payload

A small Module-LOD scene for one file:

```json
{
  "apiVersion": 1,
  "revision": 1842,
  "canvasId": "canvas_root",
  "level": "module",
  "camera": { "x": 1240, "y": 860, "zoom": 0.82, "viewport": { "width": 1440, "height": 900 }, "dpr": 2 },
  "extent": { "x": 0, "y": 0, "w": 3200, "h": 1800 },
  "nodes": [
    {
      "id": "n_file_literals",
      "kind": "file",
      "name": "literals.rs",
      "qualifiedName": "regex::literals",
      "x": 1040, "y": 760, "w": 520, "h": 360,
      "parentId": "n_dir_src",
      "depth": 3,
      "flags": { "isTest": false, "isAsync": false, "isStatic": false, "isAbstract": false, "isGeneric": false, "isExternal": false, "isGenerated": false, "isEntrypoint": false, "isDeprecated": false },
      "visibility": "module",
      "signature": null,
      "codeLines": null,
      "metrics": { "loc": 468, "complexity": 42, "fanIn": 3, "fanOut": 7 },
      "diff": null,
      "overlay": null
    },
    {
      "id": "n_tsq",
      "kind": "struct",
      "name": "TSeq",
      "qualifiedName": "regex::literals::TSeq",
      "x": 1080, "y": 820, "w": 300, "h": 220,
      "parentId": "n_file_literals",
      "depth": 4,
      "flags": { "isTest": false, "isAsync": false, "isStatic": false, "isAbstract": false, "isGeneric": false, "isExternal": false, "isGenerated": false, "isEntrypoint": false, "isDeprecated": false },
      "visibility": "public",
      "signature": "struct TSeq { seq: Vec<u8>, inexact: bool }",
      "codeLines": null,
      "metrics": { "loc": 14, "complexity": 0, "fanIn": 8, "fanOut": 2 },
      "diff": null,
      "overlay": { "pin": 1, "halo": true, "selected": false }
    }
  ],
  "edges": [
    {
      "id": "e_choose_extract",
      "from": "n_choose",
      "to": "n_extractor",
      "kind": "calls",
      "confidence": "exact",
      "points": [[1320, 980], [1400, 1000], [1460, 980], [1540, 940]],
      "width": 2,
      "count": 3
    }
  ],
  "aggregates": [],
  "boundaries": [
    { "id": "b_regex_syntax", "label": "regex-syntax", "direction": "out", "count": 4, "x": 1580, "y": 900 }
  ]
}
```

---

## B. Example explain overlay (Markdown + frontmatter)

```markdown
---
tessera_overlay: explain
api_version: 1
title: How a pattern becomes a list of paths
scope: [n_main]
base_revision: 1842
generated_at: 2026-12-13T10:00:00Z
provider: vscode-lm
model: example-model
schema_hash: b3:5a1c…
---

# How a pattern becomes a list of paths

The path from fd’s argv through its Config and parallel directory walk to the
lines printed on stdout.

## Turning argv into a Config

`run` reads the command line into an [`Opts`](tessera://node/n_opts) and then
spends most of its length turning that into a search configuration. The working
directory is set first ([`set_working_dir`](tessera://node/n_setwd)), because
every later path is resolved against it.

The rules that decide what is searched — hidden files, ignore files, depth —
are settled once in [`construct_config`](tessera://node/n_config).

## Walking, in parallel

[`walk::scan`](tessera://node/n_scan) is a one-line front door onto
[`WorkerState::scan`](tessera://node/n_worker_scan), which is where the speed
comes from. [`build_walker`](tessera://node/n_build_walker) configures the
ignore crate’s parallel walk from the Config.

The channel is deliberately bounded — a fast disk on a slow terminal would
otherwise buffer an entire filesystem into memory.
```

Claim IDs are stored in the JSON overlay; the Markdown uses human-readable links for portability. The renderer prefers the JSON anchors and falls back to parsing `tessera://` links.

---

## C. Example walkthrough overlay

```json
{
  "apiVersion": 1,
  "title": "How a record reaches a logger",
  "summary": "The path from an info! call site through the crate's private API to the log implementation installed by set_logger.",
  "groups": [
    {
      "id": "g_call_site",
      "title": "Call site macros",
      "summary": "The level macros expand in the caller's crate. Each rewrites the call into a level check and a single call into the private API.",
      "steps": [
        {
          "id": "s1",
          "title": "The macro at the call site",
          "narration": "`info!` expands into a level check plus a call to the hidden `__private_api` bridge. Nothing else runs when the record is filtered out.",
          "anchors": [
            { "kind": "node", "nodeId": "n_info_macro", "label": "info!" },
            { "kind": "range", "file": "src/macros.rs", "range": { "start": { "line": 40, "character": 4 }, "end": { "line": 52, "character": 5 } }, "label": "macro body" }
          ],
          "highlightNodeIds": ["n_info_macro", "n_private_log"],
          "highlightEdgeIds": ["e_info_private"],
          "camera": { "fitNodeIds": ["n_info_macro", "n_private_log"], "padding": 80 },
          "isolate": false,
          "durationMs": 6000
        },
        {
          "id": "s2",
          "title": "The private bridge",
          "narration": "The hidden entry point normalises the macro's generics, builds the record, and stands in for a logger that may not be installed yet.",
          "anchors": [
            { "kind": "node", "nodeId": "n_private_log", "label": "__private_api::log" }
          ],
          "highlightNodeIds": ["n_private_log"],
          "highlightEdgeIds": [],
          "camera": { "fitNodeIds": ["n_private_log"], "zoom": 1.2 },
          "isolate": true,
          "durationMs": 6000
        }
      ]
    },
    {
      "id": "g_record",
      "title": "Record construction",
      "summary": "The immutable value a logger receives, and the builder that is the only way to make one.",
      "steps": [
        {
          "id": "s3",
          "title": "Record and RecordBuilder",
          "narration": "The record is built once and then frozen. The builder is the only construction path, which keeps the lifetime and metadata rules in one place.",
          "anchors": [
            { "kind": "node", "nodeId": "n_record", "label": "Record" },
            { "kind": "node", "nodeId": "n_record_builder", "label": "RecordBuilder" }
          ],
          "highlightNodeIds": ["n_record", "n_record_builder"],
          "highlightEdgeIds": ["e_builder_build"],
          "camera": { "fitNodeIds": ["n_record", "n_record_builder"], "padding": 100 },
          "isolate": false,
          "durationMs": 6000
        }
      ]
    }
  ],
  "model": { "provider": "vscode-lm", "model": "example-model", "generatedAt": "2026-12-13T10:05:00Z", "baseRevision": 1842 }
}
```

---

## D. Example diff payload (abridged)

```json
{
  "apiVersion": 1,
  "base": { "treeSha": "7d71d2d…", "label": "7d71d2d" },
  "head": { "treeSha": "af8c386…", "label": "af8c386" },
  "stats": {
    "files": 4,
    "nodesAddedCount": 2,
    "nodesRemovedCount": 1,
    "nodesModifiedCount": 9,
    "nodesMovedCount": 0,
    "edgesAddedCount": 3,
    "edgesRemovedCount": 2,
    "byKind": { "function": { "added": 1, "removed": 0, "modified": 6 } }
  },
  "nodes": [
    {
      "id": "n_choose",
      "baseId": "n_choose",
      "headId": "n_choose",
      "status": "modified",
      "change": "mixed",
      "bits": ["signature", "body"],
      "baseRange": { "start": { "line": 411, "character": 4 }, "end": { "line": 468, "character": 5 } },
      "headRange": { "start": { "line": 411, "character": 4 }, "end": { "line": 476, "character": 5 } },
      "stats": { "added": 8, "removed": 3 },
      "movedFrom": null,
      "movedTo": null,
      "similarity": null
    },
    {
      "id": "n_new_helper",
      "baseId": null,
      "headId": "n_new_helper",
      "status": "added",
      "change": "added",
      "bits": ["body"],
      "baseRange": null,
      "headRange": { "start": { "line": 480, "character": 4 }, "end": { "line": 492, "character": 5 } },
      "stats": { "added": 12, "removed": 0 },
      "movedFrom": null,
      "movedTo": null,
      "similarity": null
    }
  ],
  "edges": [
    {
      "id": "e_choose_helper",
      "status": "added",
      "kind": "calls",
      "baseFrom": null,
      "baseTo": null,
      "headFrom": "n_choose",
      "headTo": "n_new_helper",
      "countDelta": 1
    }
  ],
  "scopes": [
    {
      "id": "scope_literals",
      "file": "crates/regex/src/literals.rs",
      "kind": "file",
      "stats": { "added": 12, "removed": 3, "modified": 9 },
      "children": ["n_choose", "n_new_helper"]
    }
  ],
  "hunks": [
    { "file": "crates/regex/src/literals.rs", "added": 8, "removed": 3, "ranges": [{ "start": 411, "end": 492 }] }
  ],
  "warnings": []
}
```

---

## E. Settings reference

| Setting | Type | Default | Scope | Description |
|---|---|---|---|---|
| `tessera.enabled` | boolean | `true` | window | Master switch |
| `tessera.indexOnOpen` | boolean | `true` | window | Auto-index trusted workspaces |
| `tessera.languages` | string[] | `["rust","typescript","javascript","python","java","go"]` | resource | Enabled adapters |
| `tessera.exclude` | string[] | `[]` | resource | Extra globs excluded from indexing |
| `tessera.include` | string[] | `[]` | resource | Globs that override defaults |
| `tessera.maxFileSizeKb` | number | `2048` | resource | Skip files larger than this |
| `tessera.java.sourceRoots` | string[] | `[]` | resource | Extra Java source roots beyond Maven/Gradle |
| `tessera.java.indexGenerated` | boolean | `true` | resource | Index generated sources present on disk |
| `tessera.java.buildTool` | enum | `"auto"` | resource | `auto`/`maven`/`gradle`; manifests only, no build |
| `tessera.go.indexVendor` | boolean | `false` | resource | Index `vendor/` internals instead of a boundary |
| `tessera.go.useGoList` | boolean | `false` | resource | Offline `go list` refinement; never downloads |
| `tessera.indexDependencies` | boolean | `false` | resource | Index node_modules/vendor internals (not v1) |
| `tessera.semantic.enrichment` | enum | `"on-demand"` | resource | `off` / `on-demand` / `background` |
| `tessera.semantic.provider` | enum | `"auto"` | resource | `auto` / `lsp` / `scip` |
| `tessera.semantic.budgetMs` | number | `30000` | resource | Per-revision enrichment budget |
| `tessera.engine.path` | string | `""` | machine | Override the bundled engine binary |
| `tessera.engine.logLevel` | enum | `"info"` | window | `error`/`warn`/`info`/`debug`/`trace` |
| `tessera.map.defaultLevel` | enum | `"architecture"` | window | `architecture`/`package`/`module`/`code` |
| `tessera.map.followEditor` | boolean | `true` | window | Editor cursor selects map node |
| `tessera.map.focusMode` | boolean | `true` | window | Dim unrelated nodes on selection |
| `tessera.map.bundleEdges` | boolean | `true` | window | Hierarchical edge bundling at Architecture |
| `tessera.map.showExternalDependencies` | boolean | `true` | window | External package blocks |
| `tessera.map.showTests` | boolean | `true` | window | Test nodes |
| `tessera.map.animateFlow` | boolean | `false` | window | Animated wire dashes |
| `tessera.map.codeLines` | number | `6` | window | Lines shown at Code LOD (0–12) |
| `tessera.map.edgeKinds` | string[] | `["imports","references","calls","implements","extends","depends_on"]` | window | Default visible edges |
| `tessera.map.performanceMode` | enum | `"auto"` | window | `auto`/`quality`/`speed` |
| `tessera.editor.codeLens` | boolean | `true` | resource | Show map CodeLens |
| `tessera.editor.codeLensMinFanIn` | number | `0` | resource | Minimum fan-in to show |
| `tessera.editor.hover` | boolean | `false` | resource | Augment language hover |
| `tessera.editor.decorations` | boolean | `false` | resource | Explorer diff/unresolved badges |
| `tessera.diff.isolateChanges` | boolean | `true` | window | Diff mode isolates changes |
| `tessera.diff.openCodeOnSelect` | boolean | `false` | window | Auto-open before/after on select |
| `tessera.diff.showWhitespace` | boolean | `false` | window | Include whitespace-only changes |
| `tessera.diff.maxFiles` | number | `3000` | window | Cap changed files for a diff |
| `tessera.github.apiBaseUrl` | string | `"https://api.github.com"` | window | GitHub Enterprise support |
| `tessera.ai.provider` | enum | `"vscode-lm"` | window | `vscode-lm`/`anthropic`/`openai`/`ollama`/`none` |
| `tessera.ai.model` | string | `""` | window | Empty = picker |
| `tessera.ai.consent` | enum | `"ask"` | window | `ask`/`always`/`never` |
| `tessera.ai.maxContextTokens` | number | `40000` | window | Context pack budget |
| `tessera.ai.maxOutputTokens` | number | `8000` | window | Output cap |
| `tessera.ai.openCodeOnCitation` | boolean | `true` | window | Citation click opens editor |
| `tessera.ai.ollamaBaseUrl` | string | `"http://127.0.0.1:11434"` | window | Local model endpoint |
| `tessera.agent.default` | enum | `"claude-code"` | window | Default terminal profile |
| `tessera.agent.autoRunPrompt` | boolean | `false` | window | Execute prompt instead of inserting |
| `tessera.agent.sessionRetentionDays` | number | `7` | window | Context pack retention |
| `tessera.mcp.enabled` | boolean | `true` | window | Expose MCP/LM tools |
| `tessera.mcp.allowWrite` | boolean | `false` | window | Allow overlay writes via MCP |
| `tessera.mcp.port` | number | `0` | window | 0 = stdio only; >0 = localhost HTTP |
| `tessera.telemetry.enabled` | boolean | `false` | window | Opt-in anonymous events |
| `tessera.debug.stats` | boolean | `false` | window | Performance HUD |
| `tessera.debug.protocolTrace` | boolean | `false` | window | Log protocol frames (redacted) |

---

## F. Command reference

| Command ID | Title | Key |
|---|---|---|
| `tessera.openMap` | Tessera: Open Map | `Ctrl/Cmd+Shift+M` |
| `tessera.closeMap` | Tessera: Close Map | |
| `tessera.focusSelection` | Tessera: Show Selection on Map | `Ctrl/Cmd+Shift+.` |
| `tessera.traceSelection` | Tessera: Trace Selection | `Ctrl/Cmd+Shift+T` |
| `tessera.isolateSelection` | Tessera: Isolate Selection | `I` (map) |
| `tessera.showBlastRadius` | Tessera: Show Blast Radius | `Ctrl/Cmd+Shift+B` |
| `tessera.fitSelection` | Tessera: Fit Selection | `F` (map) |
| `tessera.fitCanvas` | Tessera: Fit Canvas | `Shift+F` (map) |
| `tessera.arrangeMap` | Tessera: Arrange Map | |
| `tessera.resetLayout` | Tessera: Reset Layout | |
| `tessera.toggleFocusMode` | Tessera: Toggle Focus Mode | `Alt+F` (map) |
| `tessera.toggleLayers` | Tessera: Toggle Layers | |
| `tessera.search` | Tessera: Search Map | `Ctrl/Cmd+F` (map) |
| `tessera.openSource` | Tessera: Open Source | `Enter` (map) |
| `tessera.copyReference` | Tessera: Copy Reference | |
| `tessera.copyMapLink` | Tessera: Copy Map Link | |
| `tessera.diffWorkingTree` | Tessera: Diff Working Tree | |
| `tessera.diffCommit` | Tessera: Diff Commit… | |
| `tessera.diffRange` | Tessera: Diff Range… | |
| `tessera.diffPullRequest` | Tessera: Diff Pull Request… | |
| `tessera.stopDiff` | Tessera: Stop Diff Isolation | |
| `tessera.explainSelection` | Tessera: Explain Selection | |
| `tessera.explainDiff` | Tessera: Explain Diff | |
| `tessera.walkthroughSelection` | Tessera: Create Walkthrough | |
| `tessera.chooseModel` | Tessera: Choose AI Model | |
| `tessera.cancelAi` | Tessera: Cancel AI Request | |
| `tessera.dispatchAgent` | Tessera: Dispatch Agent… | |
| `tessera.openAgentTerminal` | Tessera: Open Agent Terminal | |
| `tessera.copyMcpConfig` | Tessera: Copy MCP Config | |
| `tessera.installMcpConfig` | Tessera: Install MCP Config | |
| `tessera.agentSocket` | (internal) Print the local socket path | Used in terminal profile `env`; not in the palette |
| `tessera.activeCanvas` | (internal) Print the active canvas id | Used in terminal profile `env`; not in the palette |
| `tessera.cliDir` | (internal) Print the CLI directory | Used in terminal profile `env`; not in the palette |
| `tessera.reindex` | Tessera: Rebuild Index | |
| `tessera.reindexChanged` | Tessera: Re-index Changed Files | |
| `tessera.clearCache` | Tessera: Clear Cache | |
| `tessera.showIndex` | Tessera: Show Index Status | |
| `tessera.showLogs` | Tessera: Show Logs | |
| `tessera.copyDiagnostics` | Tessera: Copy Diagnostics | |
| `tessera.exportMap` | Tessera: Export Map… | |
| `tessera.doctor` | Tessera: Run Doctor | |

Context keys: `tessera.hasWorkspace`, `tessera.isTrusted`, `tessera.isIndexed`, `tessera.hasSelection`, `tessera.isDiff`, `tessera.mapFocus`, `tessera.aiAvailable`, `tessera.agentAvailable`.

---

## G. Map keybindings

Scoped with `when: "tessera.mapFocus"`:

| Key | Action |
|---|---|
| `+` / `-` | Zoom in/out |
| `0` | Reset zoom to 100% |
| `Ctrl/Cmd+0` | Fit canvas |
| `F` | Fit selection |
| `Shift+F` | Fit canvas |
| `Alt+F` | Toggle focus mode |
| `Alt+←` / `Alt+→` | Back/forward |
| `Ctrl/Cmd+1..4` | Architecture/Package/Module/Code |
| `Space` | Select focused node |
| `Enter` | Open source |
| `I` | Isolate |
| `T` | Trace |
| `E` | Explain |
| `Esc` | Clear selection / close panel / go up |
| `Tab` / `Shift+Tab` | Next/previous block |
| Arrow keys | Spatial navigation |
| `Ctrl/Cmd+A` | Select visible |
| `Ctrl/Cmd+F` | Map search |
| `Ctrl/Cmd+Z` / `Shift+Ctrl/Cmd+Z` | Undo/redo manual positions |
| `?` | Shortcut cheatsheet |

---

## H. Protocol examples

These payloads are fixtures, not definitions. Every shape is defined once in `03 §9.4`; a test validates each example against the generated schema, so an example that drifts fails CI.

### H.1 Initialize

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "initialize",
  "params": {
    "protocolVersion": 1,
    "clientInfo": { "name": "tessera", "version": "0.1.0" },
    "workspaceFolders": [
      { "name": "ripgrep", "uri": "file:///home/user/ripgrep" }
    ],
    "capabilities": { "webview": true, "lm": true, "git": true },
    "settings": { "languages": ["rust", "typescript", "javascript", "python"], "maxFileSizeKb": 2048 }
  }
}
```

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "result": {
    "protocolVersion": 1,
    "engineVersion": "0.1.0",
    "capabilities": ["layout.incremental", "diff.semantic", "overlays", "export.svg"],
    "languages": ["rust", "typescript", "javascript", "python"],
    "cache": { "state": "warm", "revision": 1842 }
  }
}
```

### H.2 Scene request

```json
{
  "jsonrpc": "2.0",
  "id": 42,
  "method": "layout/scene",
  "params": {
    "canvasId": "canvas_root",
    "level": "module",
    "camera": { "x": 1240, "y": 860, "zoom": 0.82, "viewport": { "width": 1440, "height": 900 }, "dpr": 2 },
    "filters": { "kinds": null, "edgeKinds": ["calls", "references", "imports"], "visibility": "all" },
    "margin": 200
  }
}
```

### H.3 Progress notification

```json
{
  "jsonrpc": "2.0",
  "method": "index/progress",
  "params": { "jobId": "idx_1", "stage": "resolving", "current": 8420, "total": 12000, "message": "Binding references" }
}
```

### H.4 Delta notification

```json
{
  "jsonrpc": "2.0",
  "method": "graph/delta",
  "params": {
    "baseRevision": 1842,
    "revision": 1843,
    "nodesAdded": ["n_new_helper"],
    "nodesRemoved": [],
    "nodesChanged": ["n_choose"],
    "edgesAdded": ["e_choose_helper"],
    "edgesRemoved": [],
    "changedFiles": ["crates/regex/src/literals.rs"]
  }
}
```

### H.5 Error

```json
{
  "jsonrpc": "2.0",
  "id": 43,
  "error": {
    "code": -32001,
    "message": "Node not found",
    "data": { "retryable": false, "revision": 1843, "details": { "id": "n_missing" } }
  }
}
```

---

## I. Glossary

| Term | Meaning |
|---|---|
| **Canvas** | A saved spatial view with its own camera, filters, selection and overlays |
| **Construct** | A named code entity represented as a node (type, function, field, …) |
| **LOD** | Level of detail; Architecture/Package/Module/Code |
| **Containment** | Parent-child structure rendered as spatial nesting |
| **Edge / wire** | A real reference, call, import, implementation or dependency |
| **Evidence** | The source range proving an edge |
| **Precision tier** | `exact`, `resolved`, `syntactic`, `heuristic` |
| **Scene** | The projection of the graph for a camera + LOD, sent to the webview |
| **Snapshot** | An immutable graph for a tree SHA, used for diff |
| **Overlay** | AI-authored or diff-authored decoration anchored to real IDs |
| **Citation** | A validated link from an AI claim to a node/edge/range |
| **Isolate** | Create a new canvas scoped to a subgraph |
| **Trace** | The interaction view listing callers/callees and part usage |
| **Spatial memory** | Persisted node positions and camera across sessions |
| **MCP** | Model Context Protocol; exposes map tools to agents |
| **LM tools** | `vscode.lm.registerTool` tools for Copilot agent mode |
| **Context pack** | The bounded, curated data given to an AI/agent |
| **Blast radius** | The incoming dependency closure of a construct |

---

## J. Source notes and observed UI details

Product claims and language support come from:

- <https://www.etchpad.dev/> — hero, “How it works,” “Under the hood,” feature sections, supported languages, pricing/waitlist.
- <https://etchpad.dev/llms.txt> and <https://www.etchpad.dev/llms-full.txt> — machine-readable summary: derived map, AI layered on top, tree-sitter + language servers, deterministic blueprint, diff overlays, explain/walkthrough, Rust/TS/JS/Python, local-first, pricing.
- Product screenshots/recordings (public site) informed the UI specification:
  - Top bar with Architecture/Package/Module/Code tabs, zoom controls, help.
  - Canvas tabs (`help.rs canvas`, `main.rs canvas`, `main canvas`).
  - Nested directory/file blocks; file chips at Architecture; density strips at Package; signatures/member chips at Module; source lines at Code.
  - Hover card with kind, visibility, qualified name, signature and Explore/Callers/Dependencies actions.
  - Trace panel: source + dependency tree, Members/Order/Traced/Signatures controls, caller cycle, “go to.”
  - Isolate canvas; walkthrough groups and step player; AI overlays Read/Edit/Raw; `.tessera/docs/explain/...md`.
  - Diff sidebar: hash, Story traces/Structure, changed scopes, search, hide whitespace, stop isolating, Kind/Access/Collapse filters, file tree with stats, scope card with Exact/With Context.
  - Diff map: modified hatch, yellow selection, ghost removed nodes, before/after panes.
  - Left activity rail with map/trace/search/layers icons.

These are observations of a pre-release product; the spec intentionally defines behavior more precisely than the marketing site does. Where etchpad’s exact behavior is unknown, the spec chooses a defensible behavior and marks it as a design decision.

---

## K. Dependency and license checklist

| Dependency | License | Use | Obligation |
|---|---|---|---|
| Rust crates (tokio, serde, rayon, petgraph, redb, ignore, globset, blake3, clap, tracing, regex) | MIT/Apache-2.0 | Engine | Include notices |
| tree-sitter | MIT | Parser runtime | Notice |
| tree-sitter-rust / typescript / javascript / python | MIT | Grammars | Notice; pin versions |
| PixiJS | MIT | Renderer | Notice |
| React | MIT | Webview UI | Notice |
| zod | MIT | Validation | Notice |
| VS Code extension APIs | MIT (vscode.d.ts) | Host | Notice |
| GitHub API | Terms of service | PR metadata | Rate limits, auth |
| AI providers | Provider terms | AI calls | User consent, keys |
| Fonts (Inter/JetBrains Mono or VS Code fonts) | OFL/Apache | MSDF atlases | Include license |

Rules:

- Do not copy etchpad’s name, logo, screenshots, recordings, copy, or visual assets.
- Use original icons and palette; “spatial code map” is a descriptive category, not a trademark.
- Audit all grammar and font licenses before distribution.
- Publish a third-party notices file and a privacy policy.
- If the product is commercial, obtain legal review for patents/trademarks and the AI provider terms.

---

## L. Reference fixtures for development

| Fixture | Language | Purpose |
|---|---|---|
| `fixtures/rust-small` | Rust | All node kinds, traits, impls, modules, tests |
| `fixtures/rust-ripgrep` | Rust | Real-world scale, cross-crate deps |
| `fixtures/ts-monorepo` | TS/JS | Workspaces, tsconfig paths, JSX, re-exports |
| `fixtures/py-service` | Python | Packages, decorators, dataclasses, pytest |
| `fixtures/java-multimodule` | Java | Maven/Gradle multi-module, records, sealed types, annotations, JPMS, JUnit |
| `fixtures/go-service` | Go | Modules/workspaces, interfaces, embedding, generics, build tags, tests |
| `fixtures/jvm-go-mixed` | Java + Go | Language islands, HTTP/DB boundaries, generated protobuf on both sides |
| `fixtures/mixed` | Rust + TS + Python + Java + Go | Language islands, generated bindings |
| `fixtures/diff-corpus` | Multi | Add/remove/modify/move/rename/merge/root |
| `fixtures/large-synthetic` | Generated | 10k/100k/500k/1M LOC performance |
| `fixtures/malicious` | Multi | XSS names/comments, path traversal, huge files, symlink loops |

Each fixture has a `README.md` describing the expected graph/diff/overlay outcomes and is wired into CI.

---

## M. Naming and file conventions

- Engine binary: `tessera-engine` (`tessera-engine.exe` on Windows); CLI binary: `tessera`.
- VS Code command prefix: `tessera.`; configuration prefix: `tessera.`.
- Workspace overlay directory: `.tessera/`; storage: `<workspaceStorage>/tessera/`.
- Protocol method names: `domain/action` (`graph/node`, `layout/scene`).
- TypeScript types: `CodeNode`, `CodeEdge`, `GraphScene`, `GraphDiff`, `ExplainOverlay`, `WalkthroughOverlay`.
- Rust crates: `tess-*`; TS packages: `@tessera/*` (or your own scope).
- Node IDs: `n_` + base32; edge IDs: `e_` + base32; revision: integer.
- Time: ISO-8601 UTC in files, epoch ms in protocol where numeric.
- Paths in protocol: workspace-relative POSIX (`/`), no leading `./`; absolute only for display with an explicit flag.
