---
name: Release Check
description: Run Tessera milestone and release gates: acceptance tests, performance budgets, accessibility, security, packaging and docs.
---

# Release check

Use before tagging a milestone or publishing a pre-release.

## Read

- `docs/spec/07-roadmap-and-acceptance.md` §12 (acceptance criteria) and §13 (definition of done).
- `docs/spec/06-vscode-protocol-nfr.md` §15 (performance), §17–§19 (security/privacy/a11y), §22–§23 (testing/packaging).
- `docs/spec/09-design-system.md` §9 (design QA).

## Gates

- [ ] All unit, golden, integration and e2e tests pass on Windows/macOS/Linux.
- [ ] Benchmarks within 20% of budget (index, scene, frame, memory).
- [ ] Acceptance criteria A1–G10 are checked, with evidence links.
- [ ] Design QA passes in light/dark/HC + one community theme.
- [ ] Keyboard-only journey and screen-reader mirror pass.
- [ ] Security: CSP, path traversal, prompt injection, supply chain, secret redaction.
- [ ] No P0/P1 bugs open; P2 triaged.
- [ ] Every `shortcut:` comment is still justified, or its upgrade has landed (`grep -rn "shortcut:" crates packages`).
- [ ] Docs cover every command/setting and the derived-vs-AI model.
- [ ] Marketplace assets and third-party notices are current.
- [ ] No copied etchpad assets or branding.

## Output

A release report with pass/fail per gate, links to evidence, and a blocking-issues list. Do not tag or publish; hand the report to the human.
