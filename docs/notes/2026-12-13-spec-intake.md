# 2026-12-13 — Spec intake and naming

## What this is

The initial repository is a **docs-only** commit: spec, design system, agent operating files, skills, and backlog. No product code yet.

## Naming

- Chosen name: **Tessera** (a single tile in a mosaic; blocks form the map).
- Alternatives considered: Cairn, Holon, Sextant, Cartogram, Armature.
- The name is original; no etchpad name/logo/assets are used.
- Attribution to etchpad as the conceptual inspiration is in `../../CREDITS.md`.

## What changed from the first draft

- Java and Go are now first-class v1 adapters, not post-v1.
- A design system document (`docs/spec/09-design-system.md`) defines tokens, canvas grammar, components, motion and design QA.
- An agent build playbook (`docs/spec/10-agent-build-playbook.md`) defines workspace layout, context strategy, prompts and realistic horizons.
- Technical prefixes were renamed to Tessera:
  - commands/settings: `tessera.*`
  - workspace overlays: `.tessera/`
  - binaries: `tessera`, `tessera-engine`
  - crates: `tess-*`
  - packages: `@tessera/*`
  - env: `TESSERA_*`
- Competitor references remain as “etchpad” for attribution and parity context.

## Open questions for the human

1. ~~Confirm the MIT license and copyright holder.~~ Resolved: MIT, copyright © 2026 Vedesh Padal.
2. Confirm the six-language v1 scope (Rust, TS, JS, Python, Java, Go).
3. Confirm the first milestone: audit → scaffold → protocol handshake → one-language graph → first canvas.
4. Decide whether `.tessera/` overlays are committed by default or opt-in per repo.
5. Decide whether the first public release is a VSIX only or also a CLI/MCP-only preview.

## Resolved after review

- Repository name: `tessera` (GitHub `vedesh-padal/tessera`).
- License holder: Vedesh Padal.
- Extension identifier: `vedesh-padal.tessera` unless the Marketplace name is taken, in which case only the manifest `name` becomes `tessera-vscode`.

## Next

`TASK-001` — run the spec audit, review `docs/spec/AUDIT.md`, approve P0/P1 items, then apply them.
