import type { NodeKind } from "@tessera/protocol";

/** Hue families from 09 §4.1. Color is assigned by meaning, never by language. */
export type Hue = "slate" | "indigo" | "teal" | "amber" | "rose" | "grey";

export interface KindStyle {
  glyph: string;
  hue: Hue;
  /** Border width in px. */
  border: number;
  /** Fill opacity over the canvas background. */
  tint: number;
}

/**
 * The design map for every node kind (09 §4.1, §10).
 *
 * `Record<NodeKind, KindStyle>` is deliberate: adding a kind to the generated
 * `NodeKind` without a row here is a compile error.
 */
export const nodeKindStyle: Record<NodeKind, KindStyle> = {
  // Structure
  workspace: { glyph: "▣", hue: "slate", border: 1.0, tint: 0.1 },
  package: { glyph: "{}", hue: "slate", border: 1.0, tint: 0.1 },
  crate: { glyph: "{}", hue: "slate", border: 1.0, tint: 0.1 },
  module: { glyph: "{}", hue: "slate", border: 1.0, tint: 0.1 },
  file: { glyph: "▤", hue: "slate", border: 1.0, tint: 0.1 },
  directory: { glyph: "▸", hue: "slate", border: 1.0, tint: 0.1 },
  // Type
  class: { glyph: "C", hue: "indigo", border: 1.5, tint: 0.16 },
  struct: { glyph: "S", hue: "indigo", border: 1.5, tint: 0.16 },
  interface: { glyph: "I", hue: "indigo", border: 1.5, tint: 0.16 },
  trait: { glyph: "T", hue: "indigo", border: 1.5, tint: 0.16 },
  enum: { glyph: "E", hue: "indigo", border: 1.5, tint: 0.16 },
  union: { glyph: "∪", hue: "indigo", border: 1.5, tint: 0.16 },
  type_alias: { glyph: "A", hue: "indigo", border: 1.5, tint: 0.16 },
  // Callable
  function: { glyph: "ƒ", hue: "teal", border: 1.5, tint: 0.18 },
  method: { glyph: "λ", hue: "teal", border: 1.5, tint: 0.18 },
  constructor: { glyph: "◇", hue: "teal", border: 1.5, tint: 0.18 },
  // Data
  field: { glyph: "•", hue: "amber", border: 1.0, tint: 0.14 },
  constant: { glyph: "#", hue: "amber", border: 1.0, tint: 0.14 },
  static: { glyph: "#", hue: "amber", border: 1.0, tint: 0.14 },
  variant: { glyph: "◆", hue: "amber", border: 1.0, tint: 0.14 },
  // Meta
  macro: { glyph: "!", hue: "rose", border: 1.0, tint: 0.14 },
  decorator: { glyph: "@", hue: "rose", border: 1.0, tint: 0.14 },
  // Boundary
  external_package: { glyph: "⇥", hue: "grey", border: 1.0, tint: 0.08 },
};
