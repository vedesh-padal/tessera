# Credits and attribution

## Conceptual inspiration: etchpad

Tessera exists because of the idea behind [etchpad](https://www.etchpad.dev/): a codebase rendered as a live, spatial wiring diagram, with AI explanations and diffs layered on top of a derived semantic model.

We credit etchpad as the **conceptual inspiration** and link to their public site. We do not claim the idea as ours, and we do not imply endorsement.

Tessera is an **independent, clean-room implementation** for VS Code. It is not affiliated with, sponsored by, or endorsed by etchpad or its owners.

## What we do not use

To keep the boundary clear, this project does not copy or redistribute:

- etchpad's name, logo, wordmark, icons, or other brand assets;
- etchpad's screenshots, recordings, marketing copy, or visual design;
- etchpad's source code or binaries;
- any proprietary specification or internal documentation.

The feature set in `docs/spec/` is described from publicly available material (the product site, `llms.txt`, and public screenshots) and then specified independently. Where etchpad's exact behavior is unknown, the spec chooses a defensible behavior and marks it as a design decision.

"Etchpad" and any associated marks belong to their respective owners. References to etchpad in this repository are nominative and for attribution only.

## If something is wrong

If you believe this project uses an asset or text too close to your work, please open an issue or contact the maintainers. We will remove or replace it.

## Other inspirations and dependencies

Tessera stands on the shoulders of open-source work, including:

- [tree-sitter](https://tree-sitter.github.io/tree-sitter/) and the language grammars;
- [rust-analyzer](https://rust-analyzer.github.io/), [gopls](https://go.dev/gopls), [Eclipse JDT LS](https://github.com/eclipse-jdtls/eclipse.jdt.ls), [pyright](https://github.com/microsoft/pyright), and the TypeScript language server;
- [SCIP](https://github.com/sourcegraph/scip) for code intelligence indexing;
- [PixiJS](https://pixijs.com/) for the WebGL renderer;
- [Ponytail](https://github.com/DietrichGebert/ponytail) (MIT) for the reuse ladder and the "lazy about the solution, never about the change" framing in `.opencode/skills/implement-task` — ideas only, no files copied;
- the [VS Code extension API](https://code.visualstudio.com/api);
- the Rust, TypeScript, and Node open-source ecosystems.

Third-party license notices will be collected under `THIRD_PARTY_NOTICES.md` before the first binary release.

## Contributors

See the repository history. Add yourself in a pull request if you contribute substantially.
