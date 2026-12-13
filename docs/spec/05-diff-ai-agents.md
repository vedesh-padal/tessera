# 05 — Semantic diff, AI overlays, agents, CLI and MCP

This document covers the three layers that sit on top of the map:

1. **Diff** — the deterministic comparison of two graph revisions.
2. **AI overlays** — inference anchored to the graph, never merged into it.
3. **Agents** — Claude Code, Codex or any CLI agent querying the graph through a CLI and MCP, with edits flowing back as a live diff.

---

# Part A — Semantic diff

## 1. Why a semantic diff

A text diff answers “which characters changed.” The map needs to answer:

- Which constructs were added, removed, modified or moved?
- Which edges appeared or disappeared?
- What does each change touch (callers, dependents, tests)?
- Which changes are public API versus internal?
- What is the shape of the change across packages and modules?

The diff engine therefore compares **graph snapshots**, using the text diff only as evidence for hunk-level detail.

## 2. Diff sources

| Source | Base | Head | Notes |
|---|---|---|---|
| Working tree | `HEAD` | working tree + index | Includes staged and unstaged; untracked files optional |
| Commit | commit^ | commit | Root commit: empty base |
| Range | `A` | `B` | Any revspecs; merge-base option |
| Branch comparison | merge-base | branch | Default for “compare with main” |
| PR | merge-base(base, head) | PR head | GitHub metadata; local commit objects |
| Agent session | dispatch snapshot | current working tree | Live updates |
| Stash | stash^ | stash | Optional |

The extension resolves revspecs and validates that both commits exist locally before asking the engine to compute a diff. If a ref is missing, it offers to fetch (never silently).

## 3. Git access

- Prefer the VS Code Git extension API for repository discovery, current branch, remotes and file status.
- Use the `git` CLI for plumbing the API does not expose:
  - `git rev-parse`, `git merge-base`, `git ls-tree -r -z`, `git cat-file --batch`, `git diff --raw -z`, `git diff -U0`.
- Never mutate the working tree or index for a diff.
- Read file contents at a revision via `git cat-file --batch` into memory or a temporary read-only virtual filesystem under workspace storage. No checkout, no worktree by default.
- For very large repos, stream blobs and index files lazily; cap the diff to changed files plus their 1-hop dependency closure.
- Submodules: show as boundary nodes; do not recurse unless configured.
- LFS: if a blob is a pointer, show the pointer file and a diagnostic; do not fetch LFS content unless the user opts in.
- Ignore `.git` internals, CRLF differences (unless “show whitespace”), and mode-only changes by default.

## 4. Snapshot lifecycle

A snapshot is an immutable graph for a specific tree:

```ts
interface DiffSnapshot {
  id: string;              // content hash of tree + settings
  revision: Revision;
  treeSha: string;
  root: string;            // workspace-relative
  createdAt: string;
  stats: GraphStats;
  graph: GraphHandle;      // engine-owned, paged
}
```

- Snapshots are built by indexing a virtual filesystem view of the tree with the same adapters.
- They are cached by `treeSha + adapterConfigHash` and garbage-collected (14 days or size budget).
- The current working tree snapshot is the live graph revision; no copy is needed.
- For PRs, base and head snapshots are built from their tree SHAs; the merge base is used for a three-dot comparison by default.
- Snapshot indexing runs in the background with progress; the diff canvas opens at the file/scope level immediately and fills in symbols as they resolve.

## 5. Matching algorithm

### 5.1 Node matching

Given base `B` and head `H`:

1. **Exact UID match.** Same `id` → candidate for unchanged/modified.
2. **Rename/move match** for unmatched nodes, scored:
   ```
   score = 0.35 * nameSimilarity
         + 0.25 * signatureSimilarity
         + 0.20 * bodySimilarity
         + 0.10 * neighborOverlap
         + 0.10 * sameFileOrParentBonus
   ```
   - `nameSimilarity`: normalized Levenshtein + token overlap.
   - `signatureSimilarity`: token Jaccard of normalized parameter/return types.
   - `bodySimilarity`: shingle Jaccard of normalized tokens (comments/whitespace removed).
   - `neighborOverlap`: Jaccard of matched neighbor UIDs.
   - `sameFileOrParentBonus`: 1 if same file or same parent, else 0.
   - Threshold 0.62; greedy assignment by descending score; one-to-one.
3. **Remaining** base nodes → `removed`; head nodes → `added`.

Guards:

- Never match across different `kind` unless there is a strong alias rule (e.g., `struct` ↔ `class` for a language migration) and the user enables “cross-kind matching.”
- Never match across packages without neighbor evidence.
- Cap matching to 50k unmatched nodes per diff; beyond that, require exact UID and report the rest as added/removed with a warning.

### 5.2 Change classification

For matched pairs, compute hashes of normalized fields:

| Field | Changed means |
|---|---|
| `signature` | signature change (API change) |
| `body` | implementation change |
| `visibility` | access change |
| `doc` | documentation change |
| `parent`/`file` | moved |
| `flags` | e.g., async/test/generated changed |
| `relations` | implements/extends changed |

Classification bits are combined:

```ts
type ChangeKind =
  | "unchanged"
  | "added"
  | "removed"
  | "moved"
  | "signature"
  | "body"
  | "visibility"
  | "docs"
  | "metadata"
  | "mixed";
```

The UI shows `mixed` with a breakdown; the filter “Signatures” matches any node with the `signature` bit.

### 5.3 Edge matching

- Match by `(fromUid, toUid, kind)` after node matching.
- If an endpoint was renamed/moved, the edge is retargeted and marked `retargeted`.
- New pair → `added`; missing → `removed`.
- Count changes (e.g., 3 call sites → 5) mark the edge `modified` with `countDelta`.
- Evidence ranges are diffed at hunk level to produce “call site added/removed at line X.”

### 5.4 Hunk mapping

- Parse `git diff -U0` into hunks per file.
- Map each hunk’s line range to node ranges:
  - A hunk intersecting a node body marks that node’s `body` bit.
  - A hunk intersecting a signature line marks `signature`.
  - A hunk inside a node but outside any child marks the nearest containing node.
  - A hunk adding/removing a declaration is already covered by graph add/remove.
- Hunk text is stored only as a diff summary (`+12 −3`), not as full source in the graph.
- Before/after source excerpts are fetched from the snapshot on demand.

### 5.5 Moved nodes

- A node is `moved` if its UID matches but its file or containment parent changed.
- The map retains the old position as a ghost and draws a short displacement arrow to the new position.
- A “moved” filter shows only moves; useful for large refactors.

## 6. Diff payload

```ts
interface GraphDiff {
  apiVersion: 1;
  base: { treeSha: string; label: string };
  head: { treeSha: string; label: string };
  stats: {
    files: number;
    nodesAddedCount: number;
    nodesRemovedCount: number;
    nodesModifiedCount: number;
    nodesMovedCount: number;
    edgesAddedCount: number;
    edgesRemovedCount: number;
    byKind: Record<NodeKind, { added: number; removed: number; modified: number }>;
  };
  nodes: NodeDiff[];
  edges: EdgeDiff[];
  scopes: ChangedScope[];       // grouped for the sidebar tree
  hunks: FileHunkSummary[];
  warnings: string[];
}

interface NodeDiff {
  id: NodeId;
  baseId: NodeId | null;
  headId: NodeId | null;
  status: "added" | "removed" | "modified" | "moved" | "unchanged";
  change: ChangeKind;
  bits: ChangeBit[];
  baseRange: SourceRange | null;
  headRange: SourceRange | null;
  stats: { added: number; removed: number };
  movedFrom: { file: string; parentId: NodeId } | null;
  movedTo: { file: string; parentId: NodeId } | null;
  similarity: number | null;
}

interface EdgeDiff {
  id: EdgeId;
  status: "added" | "removed" | "retargeted" | "modified";
  kind: EdgeKind;
  baseFrom: NodeId | null; baseTo: NodeId | null;
  headFrom: NodeId | null; headTo: NodeId | null;
  countDelta: number;
}
```

`ChangedScope` groups nodes by package/file/type for the sidebar, carrying roll-up stats. It is computed, not stored.

## 7. Diff UI data flow

```
Diff canvas opened
  → extension requests diff/compute {base, head, options}
  → engine computes/loads snapshots and returns GraphDiff
  → extension opens Diff sidebar + canvas
  → webview requests scene with diff filter
  → engine returns SceneNode.diff = {status, change, bits, stats}
  → selecting a node requests source excerpts:
      extension.diff.getBefore(nodeId) / getAfter(nodeId)
      → engine reads from snapshot virtual FS
      → extension serves virtual documents (tessera-diff: scheme)
  → before/after panes render
```

- The before/after panes are **virtual documents in VS Code's built-in diff editor**, served by the extension through a read-only `tessera-diff:` scheme (`06 §4.6`). No temp files, no webview-rendered diff surface.
- Scroll sync, inline highlights and find come from the diff editor. Selecting a node in the map calls `revealRange` on the corresponding side; the map never postMessages scroll offsets.
- “Open full file” opens the real editor at the range on the head side.
- “Open normal diff” invokes VS Code’s built-in diff on the same two URIs.

## 8. PR flow

### 8.1 Resolution

1. Parse the URL: `github.com/<owner>/<repo>/pull/<n>` (also GitHub Enterprise hosts configured by the user).
2. Determine the local repository whose remote matches `owner/repo`; if none, offer to clone into a temporary location or use the API without a local index (v1: require a local clone).
3. Authenticate via `vscode.authentication.getSession("github", ["repo"], { createIfNone: true })` only when API access is needed.
4. Fetch metadata: title, base ref/SHA, head ref/SHA, merge-base, changed files, comments (optional).
5. Ensure commit objects exist locally: `git fetch --no-tags origin <baseSha> <headSha>` (or the PR ref). If the remote disallows SHA fetch, fetch `refs/pull/N/head` and the base branch.
6. Build base and head snapshots.
7. Open a Diff canvas named after the PR; show a PR badge and “Open on GitHub.”

### 8.2 API usage

- `GET /repos/{owner}/{repo}/pulls/{n}` — metadata.
- `GET /repos/{owner}/{repo}/pulls/{n}/files` — changed files (paginated; cap at 3,000; beyond that, compute from git).
- `GET /repos/{owner}/{repo}/pulls/{n}/comments` — review comments (optional).
- `GET /repos/{owner}/{repo}/pulls/{n}/reviews` — optional.
- Use ETag/If-None-Match caching; respect `X-RateLimit-Remaining`; back off on 403 with a clear reset time.
- Never send code to GitHub; only metadata requests.
- Enterprise: base URL from `tessera.github.apiBaseUrl`; auth provider may differ.

### 8.3 Review comments on the map

- Each comment has a path + line; map it to the node containing that range.
- Sidebar list: author, snippet, resolved state; click selects the node and opens the comment thread (read-only) in a panel.
- “Reply on GitHub” opens the browser; v1 does not post comments programmatically.

## 9. Agent session diff

- Snapshot at dispatch: `{graphRevision, gitHead, workingTreeHash}`.
- Every save re-indexes; the session diff is `snapshot → live`.
- If the agent commits, the session diff still compares to the dispatch snapshot (including the commit), so the user sees the full effect.
- The sidebar groups by “edit batches” using file mtime/save events, not by agent turns (the extension does not read the agent’s conversation).
- “Accept” clears the session overlay; “Revert” opens a confirmation and runs `git restore`/`git checkout` only after explicit confirmation.

## 10. Diff correctness tests

- Fixture repos with commits covering: added/removed/modified/moved/renamed, visibility changes, edge retargeting, renames with body edits, file moves, deletions, merges, root commit.
- Compare against a hand-authored expected `GraphDiff`.
- Incremental vs. cold: the diff of a working tree must equal the diff computed from two cold snapshots.
- Rename false-positive/false-negative corpus; threshold tuning.
- Large diff: 5,000 files, 50k nodes; UI remains responsive; stats correct.
- PR: mock GitHub API, missing refs, rate limit, enterprise URL.
- Security: no path traversal through PR file names; no execution of repository content.

---

# Part B — AI overlays

## 11. Principles

1. **Optional.** The product works fully with AI disabled.
2. **Grounded.** The model receives a curated context pack and a closed vocabulary of node/edge IDs; it may not invent constructs.
3. **Separated.** Output is stored as overlay files and rendered in an overlay layer. It never mutates the graph.
4. **Cited.** Every factual claim that is rendered as a link must resolve to a node, edge or source range. Invalid citations are visibly unanchored.
5. **User-controlled.** Provider, model, consent and token budget are explicit. No silent cloud calls.
6. **Reviewable.** Overlays are editable Markdown/JSON, versioned with their base revision and model metadata.

## 12. Provider abstraction

```ts
interface AiProvider {
  id: "vscode-lm" | "anthropic" | "openai" | "ollama" | "none";
  label: string;
  isAvailable(): Promise<boolean>;
  listModels(): Promise<AiModel[]>;
  complete(req: AiRequest, token: CancellationToken): Promise<AiResponse>;
  stream?(req: AiRequest, token: CancellationToken): AsyncIterable<AiChunk>;
}

interface AiRequest {
  model: string;
  system: string;
  messages: AiMessage[];
  maxTokens: number;
  temperature: number;       // default 0.2 for structure, 0.5 for prose
  responseFormat?: "json";
  metadata: { purpose: "explain" | "walkthrough" | "diff" | "chat"; revision: Revision };
}
```

### 12.1 Providers

| Provider | Auth | Notes |
|---|---|---|
| `vscode-lm` | VS Code / Copilot session | Preferred default; model picker from `vscode.lm.selectChatModels`; respects user entitlements |
| `anthropic` | API key in `context.secrets` | Direct Messages API; user-supplied key |
| `openai` | API key | OpenAI-compatible base URL (Azure, local gateways); configurable |
| `ollama` | none/local | Local models; default `http://127.0.0.1:11434`; no code leaves machine |
| `none` | — | AI disabled by configuration. `tessera.ai.provider: "none"` is the explicit off switch; no provider is constructed, Explain/Walkthrough/Diff-narrative actions are disabled with a "Configure model" link, and cached overlays stay readable. Mirrors the AI-unavailable state in `09 §5.10`. |

- The provider/model is selected per workspace; a status bar item shows the active model when AI is enabled.
- `vscode.lm` is called only in the extension host; the engine never sees credentials.
- If the selected model lacks a large context window, the context pack is truncated by priority and the UI warns.
- There is no `custom` provider in v1: the OpenAI-compatible row already covers Azure, local gateways and self-hosted endpoints via a configurable base URL, and an arbitrary command provider has no settings surface or consent story.
- Model capability metadata (context size, JSON mode) is cached and user-overridable.

### 12.2 Consent

Before the first cloud call per workspace/provider:

```
Tessera will send selected source excerpts and the graph context to <provider>/<model>.
No repository is uploaded wholesale. [Show what will be sent] [Allow once] [Always allow] [Cancel]
```

- “Show what will be sent” opens the exact prompt/context pack (redacted secrets).
- `tessera.ai.consent` = `ask` | `always` | `never`; `never` disables cloud providers but allows local Ollama.
- Consent is stored per workspace + provider, not globally.
- Revoking consent also clears cached prompts containing source, not generated overlays (which the user may keep).

### 12.3 Context pack

Built by the engine, not the model:

```ts
interface AiContextPack {
  purpose: "explain" | "walkthrough" | "diff";
  revision: Revision;
  scope: { rootIds: NodeId[]; kind: "selection" | "file" | "package" | "diff" | "workspace" };
  nodes: ContextNode[];         // id, kind, name, qualifiedName, signature, range, doc (trimmed), metrics
  edges: ContextEdge[];         // from, to, kind, count, confidence
  source: ContextSource[];      // file, range, text (trimmed), why included
  diff?: GraphDiffSummary;      // if purpose is diff
  conventions?: string[];       // AGENTS.md/CLAUDE.md excerpts, opt-in
  budget: { maxTokens: number; used: number; truncated: boolean };
}

interface ContextSource {
  file: string;
  range: SourceRange;
  text: string;
  nodeId: NodeId;
  reason: "selected" | "caller" | "callee" | "changed" | "type" | "test";
}
```

Priority when truncating:

1. Selected/root node signatures and bodies.
2. Changed nodes and hunks (diff).
3. Direct callers/callees (signatures + call sites).
4. Type relationships and fields.
5. One-hop neighbors.
6. Doc comments and conventions.
7. Tests.

Hard caps: 40k tokens default, 80k max; 40 lines per source excerpt; 500 nodes; 1,000 edges. The pack includes a manifest of what was omitted, so the model can say “context truncated” rather than guessing.

## 13. Explain contract

### 13.1 Output schema

The model must return JSON matching this schema (no markdown fences):

```ts
interface ExplainOverlay {
  apiVersion: 1;
  title: string;
  scope: { rootIds: NodeId[]; summary: string };
  summary: string;
  sections: ExplainSection[];
  claims: ExplainClaim[];
  model: { provider: string; model: string; generatedAt: string; baseRevision: Revision };
}

interface ExplainSection {
  id: string;
  title: string;
  body: string;                 // Markdown, no HTML
  anchorIds: NodeId[];          // constructs this section is about
  order: number;
}

interface ExplainClaim {
  id: string;
  text: string;                 // one or two sentences
  anchors: ClaimAnchor[];
  confidence: "high" | "medium" | "low";
}

interface ClaimAnchor {
  kind: "node" | "edge" | "range";
  nodeId?: NodeId;
  edgeId?: EdgeId;
  file?: string;
  range?: SourceRange;
  label: string;                // how it appears in prose
}
```

Rules:

- At most 40 sections, 120 claims, 400 anchors.
- Every claim used in prose must appear in `claims`; prose may contain `[[claim:id]]` placeholders that the renderer replaces with links.
- Anchors must use IDs from the context pack. No new IDs.
- If the model cannot anchor a claim, it must omit the claim or mark `confidence: "low"` with no anchor; the renderer shows it as unanchored.
- The overlay is invalid if the JSON fails schema validation; one repair attempt is allowed, then the operation fails with a readable error.

### 13.2 Rendered document

- Title, scope summary, sections in order.
- Prose is sanitized Markdown; `[[claim:id]]` becomes a link/pill with the anchor labels.
- Clicking a claim pans/zooms to the first anchor and highlights all anchors; if multiple, cycles.
- A section header shows the number of anchors and a “focus” button.
- The map shows numbered pins for sections; the selected section highlights its anchors.
- “Edit” opens the Markdown source; “Raw” shows the JSON with validation status.

### 13.3 Example output

```json
{
  "apiVersion": 1,
  "title": "How a pattern becomes a list of paths",
  "scope": { "rootIds": ["n_main"], "summary": "The path from fd's argv through its Config and directory walk to the lines printed on stdout." },
  "summary": "main delegates to run, which turns argv into Config, then walks directories and prints matches.",
  "sections": [
    {
      "id": "s1",
      "title": "Turning argv into a Config",
      "body": "`run` reads the command line into an [`Opts`](claim:c1), then spends most of its length turning that into a search configuration.",
      "anchorIds": ["n_run"],
      "order": 1
    }
  ],
  "claims": [
    {
      "id": "c1",
      "text": "run parses argv into Opts before constructing the config.",
      "anchors": [
        { "kind": "node", "nodeId": "n_opts", "label": "Opts" },
        { "kind": "range", "file": "src/main.rs", "range": { "start": { "line": 120, "character": 4 }, "end": { "line": 126, "character": 5 } }, "label": "argv parsing" }
      ],
      "confidence": "high"
    }
  ],
  "model": { "provider": "vscode-lm", "model": "…", "generatedAt": "2026-12-13T10:00:00Z", "baseRevision": 1842 }
}
```

## 14. Walkthrough contract

### 14.1 Output schema

```ts
interface WalkthroughOverlay {
  apiVersion: 1;
  title: string;
  summary: string;
  groups: WalkthroughGroup[];
  model: ModelInfo;
}

interface WalkthroughGroup {
  id: string;
  title: string;
  summary: string;
  steps: WalkthroughStep[];
}

interface WalkthroughStep {
  id: string;
  title: string;
  narration: string;             // Markdown, sanitized
  anchors: ClaimAnchor[];
  highlightNodeIds: NodeId[];
  highlightEdgeIds: EdgeId[];
  camera: { fitNodeIds: NodeId[]; zoom?: number; padding?: number };
  isolate: boolean;
  durationMs?: number;
}
```

Rules:

- 2–12 groups, 1–20 steps each; total steps ≤ 80.
- Every `highlightNodeIds`/`highlightEdgeIds` must exist in the revision; unknown IDs are dropped with a warning (the step still renders).
- `camera.fitNodeIds` must be non-empty; if resolution fails, fall back to the step’s first valid anchor.
- The player never auto-advances without user action unless “play” is pressed.
- Transitions are 300 ms; reduced motion makes them instant.

### 14.2 Player behavior

- Group list in the sidebar; current group expanded; step list with checkmarks.
- Controls: previous/next, play/pause, speed, loop, “follow camera,” “isolate canvas.”
- Selecting a step:
  - Sets camera to fit the step’s nodes.
  - Highlights nodes/edges.
  - Dims unrelated nodes (focus mode).
  - Renders the narration in the sidebar and a floating card near the focused node.
- The map draws a path ribbon through consecutive steps’ focus nodes, with numbered markers.
- Direct entry to any step is allowed; the path shows progress up to that step.
- The overlay can be exported as Markdown with embedded map links.

## 15. Diff narrative contract

```ts
interface DiffNarrative {
  apiVersion: 1;
  title: string;
  summary: string;
  groups: {
    id: string;
    title: string;
    intent: string;              // what the change is trying to do
    claims: ExplainClaim[];      // anchors must be changed nodes/edges/hunks
    risk: "low" | "medium" | "high";
  }[];
  model: ModelInfo;
}
```

- Anchors may reference `baseId` or `headId`; the renderer resolves both and shows a before/after chip.
- Claims may cite a hunk range; clicking opens the before/after panes at that hunk.
- Risk is advisory, not a gate; it is never rendered as a security verdict.
- The “Structure” tab remains deterministic; the narrative is explicitly labeled “AI.”

## 16. Citation validation

Every anchor goes through the engine:

```
resolveCitation(anchor, revision):
  if kind == "node": node exists? range valid? return ResolvedAnchor
  if kind == "edge": edge exists? endpoints exist? return
  if kind == "range": file exists? range inside file? return
  else: invalid
```

Rules:

- A node anchor is valid if the node exists in the target revision (or either side of a diff).
- A range anchor is valid if the file exists and the range is within the file length; it does not need to be inside a node.
- An edge anchor is valid if the edge exists; for a diff, if it exists in either side.
- Invalid anchors:
  - The claim is kept but marked `unanchored: true`.
  - It is rendered as plain text with a warning icon and no link.
  - It is excluded from map pins/path ribbons.
  - The overlay header shows “3 claims could not be anchored.”
- The validator never “snaps” an anchor to the nearest node. That would manufacture a citation.

## 17. Overlay storage and versioning

```
.tessera/docs/explain/<slug>.md          # rendered Markdown with frontmatter
.tessera/overlays/explain/<slug>.json    # machine-readable overlay
.tessera/docs/diff/<sha>-story.md
.tessera/overlays/diff/<sha>.json
.tessera/overlays/walkthroughs/<slug>.json
```

Frontmatter:

```yaml
---
tessera_overlay: explain
api_version: 1
title: How a pattern becomes a list of paths
scope: [n_main]
base_revision: 1842
generated_at: 2026-12-13T10:00:00Z
provider: vscode-lm
model: gpt-...
schema_hash: b3:...
---
```

- The extension writes overlays only after validation.
- The user chooses whether `.tessera/` is committed; the extension never commits.
- Staleness: if `base_revision` is older than the current revision by more than a threshold (default 50 changed nodes), show a banner with a **Refresh** action. Refreshing regenerates in place, preserving the filename and adding a revision history entry.
- Overlays are content-addressed for caching; identical requests reuse the cached result (`hash(contextPack + model + promptVersion)`).
- Deleting an overlay removes both files; a confirmation is required.

## 18. Prompt templates

System prompt (explain):

```
You are Tessera's explanation layer. You are given a closed set of code constructs
and the real references between them. Your job is to explain the selected scope.

Hard rules:
- Only use node IDs and edge IDs that appear in CONTEXT.
- Never invent a construct, file, function, or reference.
- Every factual claim must cite at least one anchor from CONTEXT.
- If the context is insufficient, say so; do not guess.
- Do not describe code you were not given.
- Output ONLY JSON matching the schema. No markdown fences, no commentary.

Aim for a senior engineer's mental model: what the scope is for, how data flows,
where the boundaries are, and what is surprising. Avoid restating signatures.
```

User prompt (explain):

```
TASK: Explain the scope for a senior engineer who is new to this repository.
SCOPE: {{scopeKind}} rooted at {{rootNames}}
AUDIENCE: {{audience}} (default: experienced engineer, new to this codebase)
DEPTH: {{depth}} (default: 3 sections, 12 claims max)
CONTEXT:
{{contextPackJson}}
SCHEMA:
{{explainSchemaJson}}
```

Walkthrough prompt adds:

```
Produce a visual walkthrough: an ordered path through the scope that teaches how it works.
Each step must focus on real constructs and be understandable without reading the prose first.
Prefer 3–7 groups and 8–20 steps. The camera should fit the step's anchors.
```

Diff prompt adds:

```
The user is reviewing a change. Explain what changed, why it might have changed,
and what it touches. Group by intent, not by file. Cite changed nodes and hunks.
Flag risks only when the graph supports them (new public API, removed callers,
changed signatures with external dependents, cycles introduced). Do not claim
runtime behavior you cannot see.
```

Model parameters:

- `temperature: 0.2` for explain/walkthrough/diff structure.
- `maxTokens`: computed from scope size, capped at 8k output.
- JSON mode if the provider supports it; otherwise a strict “JSON only” instruction plus a repair pass.
- A “concise” and “deep” variant adjust section/claim counts, not the schema.

## 19. AI privacy, cost and failure

- The UI shows an estimated token count and cost before a large call (if pricing is known); the user can cancel.
- No repository-wide upload. The context pack is bounded and shown on request.
- Secrets are redacted from source excerpts using VS Code’s secret detection heuristics plus a conservative regex set; the user can inspect the pack.
- Logs never contain prompts or source by default; a debug mode can log prompts locally with a warning.
- Failures:
  - Network/auth: inline error with retry and provider settings link.
  - Rate limit: backoff and a “try a smaller scope” hint.
  - Schema invalid after one repair: no partial overlay; keep the raw response behind “Show raw” for debugging.
  - Citation failure: claim marked unanchored; overlay still usable.
  - Provider `none`: no request is attempted; generation actions are disabled with the AI-unavailable state, and cached overlays remain readable.
- Cached overlays remain readable offline; regeneration requires the provider.

## 20. AI tests

- Schema validation for every overlay type, including adversarial responses (extra fields, missing anchors, unknown IDs, markdown fences).
- Citation validator: valid/invalid nodes, ranges outside files, edges in only one diff side, duplicate anchors.
- “No invented IDs” fuzz: inject random IDs; all must be rejected.
- Prompt/context truncation: never exceeds the model budget; priority order is respected.
- Provider adapters: mocked HTTP; streaming and cancellation; token accounting.
- Consent: no call without consent; `never` blocks cloud but allows Ollama.
- Staleness: refresh preserves file identity and appends history.

---

# Part C — Agents, CLI and MCP

## 21. Terminal integration

### 21.1 Profiles

```jsonc
// contributed terminal profiles
{
  "tessera.agent.claude": {
    "title": "Tessera Agent (Claude Code)",
    "icon": "sparkle",
    "env": {
      "TESSERA_WORKSPACE": "${workspaceFolder}",
      "TESSERA_SOCKET": "${command:tessera.agentSocket}",
      "TESSERA_CANVAS": "${command:tessera.activeCanvas}",
      "PATH": "${env:PATH}:${command:tessera.cliDir}"
    }
  }
}
```

- VS Code terminal profiles cannot run arbitrary commands in `env`, so `tessera.agentSocket`/`activeCanvas` are implemented by the extension writing a small `.tessera/session.env` file and the profile shell sourcing it, or by launching a wrapper script (`tessera agent-shell --profile claude`) that sets the environment and execs the agent.
- The wrapper approach is preferred: `tessera agent-shell -- claude` sets env, prints a one-line banner, then execs the command.
- The terminal is a normal VS Code terminal; shell integration is used for cwd and command detection only.
- The extension does not proxy agent credentials or conversations.

### 21.2 Dispatch

1. Build the context pack (selection/canvas/diff).
2. Write `prompt.md` and `context.json` to workspace storage `agent/<sessionId>/`.
3. Create the session snapshot.
4. Open the terminal with the wrapper and the prompt path.
5. Insert (`--insert`) or execute (`--run`) the prompt; default insert only.
6. Show a notification: “Agent session started. Changes will appear on the map.”

### 21.3 Context pack in the terminal

- `tessera context --session <id>` prints the pack as JSON or Markdown.
- `tessera context --selection` refreshes from the current map selection.
- The agent can call `tessera` directly without MCP; MCP is preferred for structured tool use.
- The prompt instructs the agent: “Use `tessera` CLI/MCP for ground truth. Do not guess node IDs. Write explanations with `tessera overlay write`.”

### 21.4 Live review

- Watcher → incremental index → session diff.
- Map pulses changed nodes; sidebar groups changes.
- The agent’s terminal output is not parsed; the extension only observes files.
- “Ask agent about this change” opens a new prompt with the changed node as context.

## 22. CLI specification

Binary: `tessera` (bundled, also available standalone). All commands support `--workspace <path>`, `--json`, `--no-color`, `--log-level`, `--help`, `--version`.

### 22.1 Global behavior

- Without `--json`, output is human-readable; with `--json`, a single JSON envelope:

```json
{ "ok": true, "data": { ... }, "warnings": [], "meta": { "revision": 1842, "durationMs": 123 } }
```

- Errors:

```json
{ "ok": false, "error": { "code": "NODE_NOT_FOUND", "message": "...", "details": {} }, "meta": {} }
```

- Exit codes: `0` success, `1` runtime error, `2` usage error, `3` not indexed, `4` not found, `5` permission/trust, `6` network/auth, `7` cancelled.
- Every command is fast when an engine is running: it connects to the local socket (`06 §8.1`, token required); otherwise it starts a short-lived engine and loads the cache.
- Output paths are workspace-relative by default; `--absolute` switches.

### 22.2 Commands

| Command | Purpose | Key flags |
|---|---|---|
| `tessera index` | Build/refresh the index | `--full`, `--changed`, `--wait`, `--json` |
| `tessera status` | Revision, file/node/edge counts, adapter health | `--json` |
| `tessera query` | Search symbols/files/packages | `--kind`, `--language`, `--visibility`, `--limit`, `--fuzzy` |
| `tessera node <id>` | Node details + metrics + ranges | `--json` |
| `tessera neighbors <id>` | In/out neighbors | `--direction in\|out\|both`, `--kind`, `--depth 1..5` |
| `tessera blast-radius <id>` | Incoming closure with distances | `--depth`, `--include-tests`, `--json` |
| `tessera path <from> <to>` | Shortest reference path | `--kind`, `--max-depth` |
| `tessera diff` | Semantic diff | `--from`, `--to`, `--working`, `--pr <url>`, `--scope <id>` |
| `tessera canvas` | List/export/create canvases | `list`, `export <id>`, `isolate <id>` |
| `tessera context` | Print the agent context pack | `--session`, `--selection`, `--canvas`, `--format json\|md` |
| `tessera explain` | Generate an explain overlay | `--scope`, `--model`, `--out`, `--json` |
| `tessera walkthrough` | Generate a walkthrough overlay | same |
| `tessera overlay` | Validate/list/write overlays | `list`, `validate <file>`, `write <file>` |
| `tessera export` | Export scene/map | `--format png\|svg\|json`, `--canvas`, `--out` |
| `tessera serve` | Local HTTP/WebSocket server | `--port`, `--token`, `--read-only` |
| `tessera mcp` | MCP server | `--stdio`, `--port`, `--token` |
| `tessera doctor` | Diagnose toolchains, grammars, binaries | `--json` |
| `tessera clean` | Clear cache/snapshots | `--snapshots`, `--index`, `--all`, `--yes` |

### 22.3 Examples

```bash
# What calls choose, two levels deep?
tessera neighbors n_7f3a --direction in --kind calls --depth 2 --json

# What breaks if I change this public function?
tessera blast-radius n_7f3a --depth 4 --json

# Semantic diff of the working tree, changed scopes only
tessera diff --working --json

# Give an agent the current selection as a Markdown pack
tessera context --selection --format md > /tmp/tessera-context.md

# Validate a generated overlay
tessera overlay validate .tessera/overlays/explain/how-it-works.json
```

### 22.4 Agent shell wrapper

```
tessera agent-shell [--profile <name>] [--prompt <file>] [--insert|--run] -- <command...>
```

- Sets `TESSERA_*`, prepends the CLI to `PATH`, prints a banner, then `exec`s the command.
- If `--prompt` is given and the target is a known agent, it can inject the prompt via the agent’s documented mechanism; otherwise it prints the prompt path.
- It never executes a prompt on its own unless `--run` is explicit.

## 23. MCP server

### 23.1 Transport and lifecycle

- Default: stdio (`tessera mcp --stdio`), launched by the agent client.
- Optional: streamable HTTP on `127.0.0.1`, random port, bearer token written to a 0600 file; no external bind unless the user opts in.
- One server per workspace; it connects to the same engine/cache. If the extension is running, it uses the local socket (`06 §8.1`); otherwise it starts an engine.
- Read-only by default. Write tools (overlay files) require `--allow-write` and a workspace-relative path.
- The server exposes `initialize`, `tools/list`, `tools/call`, `resources/list`, `resources/read`, `prompts/list`, `prompts/get`.

### 23.2 Tools

| Tool | Input | Output | Notes |
|---|---|---|---|
| `tessera_search` | `{query, kinds?, language?, limit?}` | `{results: NodeSummary[]}` | Fuzzy symbol/path search |
| `tessera_get_node` | `{id}` | `NodeDetail` | Signature, range, metrics, flags |
| `tessera_get_neighbors` | `{id, direction, kinds?, depth?}` | `{nodes, edges}` | Bounded depth ≤ 3, nodes ≤ 500 |
| `tessera_blast_radius` | `{id, depth?, includeTests?}` | `{nodes, distances, edges}` | Incoming closure |
| `tessera_get_source` | `{id, contextLines?}` | `{file, range, text}` | Cap 200 lines |
| `tessera_get_diff` | `{from?, to?, working?, scope?}` | `GraphDiffSummary` | No full source |
| `tessera_get_canvas` | `{canvasId?}` | `CanvasContext` | Current camera, selection, filters |
| `tessera_path` | `{from, to, maxDepth?}` | `{path: NodeId[]}` | Reference path |
| `tessera_validate_overlay` | `{overlay}` | `{valid, errors, unanchored}` | Pure validation |
| `tessera_write_overlay` | `{path, content}` | `{written}` | Requires `--allow-write`; path must be under `.tessera/overlays` |
| `tessera_open_in_editor` | `{id}` | `{opened}` | Side effect; disabled by default |
| `tessera_export_map` | `{canvasId?, format}` | `{path}` | Requires write |

Every tool:

- Validates inputs with JSON Schema.
- Enforces the current workspace root and revision; stale IDs return `NODE_NOT_FOUND` with the current revision.
- Caps result size; returns a `truncated` flag.
- Never returns secrets or files outside the workspace.

### 23.3 Resources

- `tessera://node/<id>` — node detail + source excerpt.
- `tessera://canvas/<id>` — canvas context.
- `tessera://diff/<base>..<head>` — diff summary.
- `tessera://context/current` — the current selection/canvas pack.
- Resources are read-only and revisioned; clients can cache by URI + revision.

### 23.4 Prompts

- `tessera/explain-scope` — arguments: scope ID/kind, depth.
- `tessera/walkthrough` — arguments: scope, group count.
- `tessera/review-diff` — arguments: base/head or working tree.
- `tessera/onboard-to-package` — arguments: package ID.

Prompts render the same system instructions used by the extension, so agent-authored and extension-authored overlays follow one contract.

### 23.5 Client configuration

Claude Code (`~/.claude.json` or project `.mcp.json`):

```json
{
  "mcpServers": {
    "tessera": {
      "command": "/path/to/tessera",
      "args": ["mcp", "--stdio", "--workspace", "/path/to/repo"]
    }
  }
}
```

Codex (`~/.codex/config.toml` or project config):

```toml
[mcp_servers.tessera]
command = "/path/to/tessera"
args = ["mcp", "--stdio", "--workspace", "/path/to/repo"]
```

The extension offers **Copy MCP Config** and **Install for Claude Code/Codex** commands that write the correct snippet (with confirmation), using the bundled binary path.

### 23.6 LM tools for Copilot

The same tool contracts are registered with `vscode.lm.registerTool` so Copilot agent mode can call them inside VS Code:

- `tessera_search`, `tessera_get_node`, `tessera_get_neighbors`, `tessera_blast_radius`, `tessera_get_diff`, `tessera_get_source`, `tessera_validate_overlay`.
- Read-only; write tools are not exposed to the model.
- Tool results are truncated and labeled with the revision.
- A `@tessera` chat participant offers `/explain`, `/trace`, `/diff`, `/blast` commands that call the same engine functions.

## 24. Agent security model

- Workspace trust is required; the engine does not start otherwise.
- The local socket is per-user (`0700` directory, `0600` socket) and requires the `0600` token from `06 §8.1`; a same-user process without the token gets `-32009`. Cross-workspace connections are rejected because the token is per workspace.
- The MCP server binds to localhost only, uses a random token, and validates the `Origin`/`Host` for HTTP.
- Write tools are off by default and restricted to `.tessera/overlays/**`; path traversal is rejected after canonicalization.
- The CLI never reads files outside the workspace except the engine’s own storage; `--workspace` must match an indexed root.
- No agent command is executed automatically by the extension; dispatch inserts a prompt, it does not run it (unless the user enables `autoRunPrompt` for that session).
- Prompt files are written with restrictive permissions; context packs are deleted after 7 days or on session end (configurable).
- The extension logs tool calls (name, duration, result size) but not source text.
- A malicious repository cannot execute code through the map: parsers are memory-safe Rust; no build scripts, macros, or language-server plugins are run as part of indexing. Language servers, if enabled, run with their own sandbox/trust settings.

## 25. Agent and CLI acceptance tests

1. `tessera neighbors --direction in` returns exactly the callers shown in Trace for the same node.
2. `blast-radius` matches the map’s highlighted closure for depths 1–5.
3. MCP tools return the same data as the CLI for identical inputs.
4. Invalid/stale IDs produce `NODE_NOT_FOUND` and never a guessed node.
5. Write tools reject paths outside `.tessera/overlays` and reject `..`.
6. HTTP MCP requires the token and rejects non-local origins.
7. An agent can complete “find the function that parses config, list its callers, and write a 5-step walkthrough” using only MCP tools.
8. The extension and an external agent produce overlays that validate against the same schema.
9. Session diff updates within 500 ms of a save and matches a cold diff.
10. No source appears in logs or diagnostics bundles.
