# Changelog

All notable changes to this project will be documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project intends to follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Initial build specification: product/UX, architecture, semantic model, layout/rendering, diff/AI/agents, VS Code protocol/NFR, roadmap/acceptance, appendix.
- Java (Maven/Gradle) and Go (modules/workspaces) as first-class v1 language adapters.
- Design system: tokens, color semantics, canvas grammar, components, motion, accessibility, design QA.
- Agent build playbook: workspace layout, context strategy, prompts, one-day plan, guardrails.
- `research` skill and `docs/notes/research/` for cited findings on external facts and risk spikes.
- Root operating files: `AGENTS.md`, `STATE.md`, `TASKS.md`, `CLAUDE.md`.
- Project skills for spec audit, implementation, review, design QA, language adapters, release checks, and spec changes.
- One-page agentic workflow with the task loop and a T3 Code kickoff prompt (`docs/agentic-workflow.md`).
- Attribution policy in `CREDITS.md`; original brand mark in `assets/brand/`.

### Changed

- Technical prefixes renamed to Tessera (`tessera.*`, `.tessera/`, `tess-*`, `@tessera/*`, `TESSERA_*`).
- Roadmap expanded to 42 weeks for the six-language launch set.
- `implement-task` rewritten around test-first vertical slices: an agreed seam, spec-shaped tests, and named anti-patterns (tautological, implementation-coupled, mock drift).
- `review-diff` split into three independent axes — Spec, Standards, Safety — so one axis's findings cannot suppress another.
- `AGENTS.md` pruned to pointers and triggers; the workflow is now a single skill table.
- `implement-task` gains the reuse ladder (smallest complete change) and a Tessera guard: lazy never means dropping evidence, confidence, or a spec requirement. Deliberate shortcuts are marked `shortcut: <limit>, <when>` and collected at release.

### Security

- Documented the threat model, path-containment rules, prompt-injection stance, and the derived-vs-AI boundary.
