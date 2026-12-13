# 0005 — Webview channel protocol

## Status

Accepted. Applies to the audit item G1 (TASK-002).

## Context

Tessera has three processes: extension host (trusted), Rust engine (trusted, separate process), and webview (sandboxed, untrusted renderer). The engine link was specified in detail. The extension ↔ webview link was described only as "postMessage" — no message names, no params, no versioning, no direction rules.

That link is also a security boundary: the webview must never be able to ask for arbitrary files, and the extension must never forward a message it does not understand into the renderer.

## Decision

Two discriminated unions, one per direction, defined in `06 §10.2` and typed in `03 §9.4`:

- Extension → webview: `init`, `scene`, `scene/patch`, `diff/state`, `overlay/pin`, `theme/changed`, `index/progress`, `error`.
- Webview → extension: `ready`, `scene/request`, `camera/changed`, `select`, `intent/open`, `overlay/request`, `search`, `canvas/command`.

Rules that make it safe and buildable:

- Every message has a `type` discriminator; unknown types are dropped and logged once, never forwarded.
- `webviewProtocolVersion` is compiled into the webview bundle; `ready` is the first message; a mismatch recreates the panel.
- No source bodies cross the channel except `scene.codeLines` at Code LOD. `intent/open` names a node; the extension opens the editor.
- 16 MB message cap; above it the scene pages by viewport.
- Both unions come from the same schema as the engine protocol, so a rename fails the build.

## Consequences

- `packages/webview` and `packages/extension` can be built in parallel against a versioned contract.
- The webview can no longer be handed an opaque `postMessage` payload "just this once"; every new message is a type change and a schema change.
- Errors inside the webview share the engine's user-facing error copy, so the two surfaces cannot drift.
- Adding a message is a two-package change plus a version bump; that friction is intentional.

## Links

- `06 §10.2`, `04 §11.3`, `02 §3.3`
- `03 §9.4` (`ThemeSnapshot`, and the lookup table)
- Audit item G1
