# Design

The design source of truth is [../spec/09-design-system.md](../spec/09-design-system.md). It covers:

- brand, mark, iconography, voice;
- tokens mapped to VS Code theme variables;
- color semantics for node kinds, edge kinds, diff states, AI overlays;
- canvas visual grammar at Architecture/Package/Module/Code;
- component specs;
- motion, accessibility, design QA, anti-patterns.

## Assets

- `assets/brand/tessera-mark.svg` — the original mark (2×2 tiles, one lifted, solid + dashed wires).
- `assets/brand/README.md` — usage rules.

## What is not here

No etchpad screenshots, logos, recordings, copy, or visual assets. See [../../CREDITS.md](../../CREDITS.md).

## When design assets are added

- Icons: 16 px grid, 1.5 px stroke, `currentColor`.
- Logo: SVG, monochrome, reads at 16 px.
- Screenshots: light/dark/high-contrast at 1280×800 and 480×800.
- Tokens: `packages/design/tokens.json` as the source of truth, generated to CSS and TS once code exists.
