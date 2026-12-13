---
name: Design QA
description: Review Tessera UI changes against the design system, themes, motion, keyboard and screen-reader requirements.
---

# Design QA

Use for any change that touches the canvas, panels, overlays, or exported visuals.

## Read

`docs/spec/09-design-system.md` and the relevant UX section in `docs/spec/01-product-and-ux.md`.

## Checklist

- Renders in Dark Modern, Light Modern, High Contrast Dark and one community theme.
- Tokens only; no hardcoded colors outside `tokens.css`.
- Node kinds have glyphs; edge kinds have dash/arrow/width differences; diff states have badges — not color alone.
- Text contrast ≥ 4.5:1; graphical objects ≥ 3:1.
- Every pointer action has a keyboard equivalent; focus ring visible.
- ARIA mirror exposes the same nodes, selection and diff state.
- Reduced motion: instant camera, no walkthrough animation, no shimmer.
- Text scales to 200% without clipping.
- Screenshots attached: 1280×800 and 480×800 for default, hover, selected, loading, empty, error, diff, AI overlay.
- Motion uses the durations/easings in 09 §3.5.
- No copied etchpad assets or visual identity.

## Output

`PASS`, or a numbered list of issues with screenshot/view and spec section. Do not edit code in this pass.
