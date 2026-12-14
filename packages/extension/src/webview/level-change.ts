import type { CameraState, SceneLevel } from "@tessera/protocol";

export interface LevelSessionState {
  level: SceneLevel | undefined;
  camera: CameraState | undefined;
  hasScene: boolean;
}

export interface LevelChangeResult {
  changed: boolean;
  request?: { camera: CameraState; level: SceneLevel };
}

/** Applies a webview `level/changed` to a session, bypassing viewport containment. */
export function applyLevelChange(
  state: LevelSessionState,
  level: SceneLevel,
): LevelChangeResult {
  if (state.level === level) {
    return { changed: false };
  }
  state.level = level;
  if (!state.hasScene || !state.camera) {
    return { changed: true };
  }
  return { changed: true, request: { camera: state.camera, level } };
}
