import type { SceneLevel } from "@tessera/protocol";

export const LEVELS: readonly SceneLevel[] = [
  "architecture",
  "package",
  "module",
  "code",
];

export const LEVEL_LABELS: Record<SceneLevel, string> = {
  architecture: "Architecture",
  package: "Package",
  module: "Module",
  code: "Code",
};

/** Normative anchors from 04 §6.2. */
export const LEVEL_ANCHORS: Record<SceneLevel, number> = {
  architecture: 0.12,
  package: 0.40,
  module: 1.00,
  code: 1.60,
};

/** Band boundaries between architecture/package, package/module, module/code. */
export const LEVEL_THRESHOLDS = [0.25, 0.55, 1.10] as const;
export const LEVEL_HYSTERESIS = 0.02;

function rawBand(zoom: number): number {
  if (zoom < LEVEL_THRESHOLDS[0]) {
    return 0;
  }
  if (zoom < LEVEL_THRESHOLDS[1]) {
    return 1;
  }
  if (zoom < LEVEL_THRESHOLDS[2]) {
    return 2;
  }
  return 3;
}

/** Chooses the LOD band from zoom with 0.02 hysteresis around each boundary. */
export function levelForZoom(zoom: number, current: SceneLevel = "module"): SceneLevel {
  let index = LEVELS.indexOf(current);
  const raw = rawBand(zoom);
  if (raw > index) {
    while (index < raw && zoom > LEVEL_THRESHOLDS[index] + LEVEL_HYSTERESIS) {
      index += 1;
    }
  } else if (raw < index) {
    while (index > raw && zoom < LEVEL_THRESHOLDS[index - 1] - LEVEL_HYSTERESIS) {
      index -= 1;
    }
  }
  return LEVELS[index];
}

export function anchorForLevel(level: SceneLevel): number {
  return LEVEL_ANCHORS[level];
}

/** Keeps the world centre fixed and moves the camera zoom to the band anchor. */
export function cameraAtAnchor(
  center: { x: number; y: number },
  level: SceneLevel,
): { x: number; y: number; zoom: number } {
  return { x: center.x, y: center.y, zoom: LEVEL_ANCHORS[level] };
}
