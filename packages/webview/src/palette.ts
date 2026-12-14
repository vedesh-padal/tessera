import { nodeKindStyle, type Hue } from "@tessera/design";
import type { GraphScene, SceneNode } from "@tessera/protocol";

export type Theme = "dark" | "light" | "hc";

/** Concrete hues for each design hue family; 09 §4.1 names the family, the theme picks the value. */
const HUES: Record<Theme, Record<Hue, number>> = {
  dark: {
    slate: 0x8b949e,
    indigo: 0x9a9cf5,
    teal: 0x2dd4bf,
    amber: 0xd9a441,
    rose: 0xf472b6,
    grey: 0x6e7681,
  },
  light: {
    slate: 0x57606a,
    indigo: 0x5b5bd6,
    teal: 0x0f766e,
    amber: 0x9a6700,
    rose: 0xbf3989,
    grey: 0x6e7781,
  },
  hc: {
    slate: 0xffffff,
    indigo: 0x00ffff,
    teal: 0x00ff00,
    amber: 0xffff00,
    rose: 0xff00ff,
    grey: 0xffffff,
  },
};

export function themeOf(): Theme {
  const value = document.documentElement.dataset.theme;
  return value === "light" || value === "hc" ? value : "dark";
}

export function hueColor(kind: SceneNode["kind"], theme: Theme): number {
  return HUES[theme][nodeKindStyle[kind].hue];
}

export function cssVar(name: string, fallback: string): string {
  const value = getComputedStyle(document.documentElement).getPropertyValue(name).trim();
  return value === "" ? fallback : value;
}

export function sceneSummary(scene: GraphScene): string {
  return sceneSummaryCounts(scene.nodes.length, scene.edges.length);
}

export function sceneSummaryCounts(nodes: number, edges: number): string {
  return `${nodes} blocks · ${edges} wires`;
}
