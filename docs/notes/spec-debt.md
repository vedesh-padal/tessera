# Spec debt

Decisions that implementation forced but the spec does not record, or records contradictorily. The loop reviews and `STATE.md` produce these; `TASK-035` clears them at a milestone boundary.

A row leaves this file only when the **spec text or the code changed** — not when someone decided it was fine. Rejected rows stay, with the reason.

| # | Where | What | Proposed resolution |
|---|---|---|---|
| 1 | 04 §4.2 vs §4.6 | §4.2 says 60 quench iterations, §4.6 says one pass plus up to three. | Amend §4.2 to "up to four passes per §4.6"; the code runs four. |
| 2 | 03 §9.4 | `protocolVersion` and `apiVersion` are literals; codegen emits `number`. | Emit a `const` for both in the schema. |
| 3 | 03 §2.3 | `pub(super)` and `pub(in path)` cannot be expressed by the union; the adapter maps them to `crate`, which overstates reach. | Add `restricted` to `Visibility`, or map to `unknown`. Pick one and say why. |
| 4 | 03 §5.1 / 04 §3.1 | Module-body file parenting is unspecified. The file is a leaf child of its module; the declarations hang off the module. | Specify it in 03 §5.1, and say whether that file card renders. |
| 5 | 04 §3.2 | The size formula needs `loc`/`memberCount`; the code uses a name heuristic (plus extracted-code sizing for Code cards). | Amend to "first pass: name heuristic and extracted code lines; loc/memberCount metrics replace it when node metrics land". |
| 6 | 06 §8 / §12 | The client request timeout has no error code; the client uses `-32003`. | Add the code to §8. |
| 7 | 02 §7.1 | "CI generates TypeScript types and zod validators"; only types are generated. | Amend to "types now; validators when an untrusted input lands", and keep the shortcut. |
| 8 | 03 §9.4 | `SceneEdge.points` is a tuple; codegen emits `number[][]`. | Accept the shape and say so, or teach the renderer tuples. |
| 9 | 06 §10.2 | The webview channel unions are hand-written in `packages/protocol/src/webview.ts`; §10.2 says both are generated from the same schema. | Add the channel to the schema/codegen, or amend §10.2 to allow a hand-written second channel. |
| 10 | 04 §2 vs 03 §9.4 | `CameraState.x/y` is the viewport centre in 04 §2, but the field names and some consumers read as a top-left origin. The scene request, scene builder and webview treat it as centre. | State the centre convention in 03 §9.4 and add a doc comment on the type; audit every camera producer. |

| 11 | 03 §9.4 | `SceneNode` has no fields for Architecture file counts/density ticks or the Code gutter start; the code adds optional `fileCount`, `density`, `codeStartLine` (omitted when absent). | Add them to §9.4 as optional LOD-scoped fields and keep the generated schema in sync. |
| 12 | 04 §6.3 / §4 | Each LOD level has its own layout and node positions/extents; positions are not shared across levels and there is no cross-fade yet. | State that positions are per-level until the transition task lands, or tie shared positions to the cross-fade work. |
| 13 | 03 §3.3 / 09 §5.3 | Architecture cards derive distinct dependency counts from render-layer aggregates; the card shows "N deps" (both directions) while `metrics.fanIn/fanOut` count base edges. | Record the card-count definition (distinct linked containers) next to the Architecture block spec. |

## Not spec debt

These are deferred features, not disagreements. They belong in `TASKS.md`.

- Wires crossing containers: `04 §7.1`'s detour is unimplemented (`TASK-034` or later).
- Four LODs specified, Module LOD built: `TASK-034`.
- `exact` confidence needs LSP/SCIP: `TASK-020`, then a provider task.
- 50k-node scale needs Barnes-Hut: after `TASK-018`.
- `tess-mcp` has no binary: `02 §7.1` already names `tessera mcp`; the binary is unbuilt.
