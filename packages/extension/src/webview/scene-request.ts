import type { CameraState, SceneLevel, SceneRequest } from "@tessera/protocol";

/** World prefetch around the viewport (`04 §6.4`). */
export const SCENE_MARGIN = 200;
/** One camera request per quiet burst (`TASK-041`). */
export const SCENE_DEBOUNCE_MS = 150;

export interface WorldWindow {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** First load omits the camera and level so the engine returns the whole scene. */
export function sceneRequest(camera?: CameraState, level?: SceneLevel): SceneRequest {
  const request: SceneRequest = {
    canvasId: "canvas_root",
    filters: {
      kinds: null,
      edgeKinds: [],
      visibility: "all",
      languages: [],
      tests: true,
      external: true,
      diff: "all",
      heatmap: "none",
    },
    margin: SCENE_MARGIN,
  };
  if (camera) {
    request.camera = camera;
  }
  if (level) {
    request.level = level;
  }
  return request;
}

/** The camera's world viewport plus prefetch margin. */
export function worldWindow(camera: CameraState, margin = SCENE_MARGIN): WorldWindow {
  const zoom = Math.max(camera.zoom, 0.05);
  const halfWidth = camera.viewport.width / zoom / 2 + margin;
  const halfHeight = camera.viewport.height / zoom / 2 + margin;
  return {
    x: camera.x - halfWidth,
    y: camera.y - halfHeight,
    w: halfWidth * 2,
    h: halfHeight * 2,
  };
}

export function contains(outer: WorldWindow, inner: WorldWindow): boolean {
  return (
    inner.x >= outer.x &&
    inner.y >= outer.y &&
    inner.x + inner.w <= outer.x + outer.w &&
    inner.y + inner.h <= outer.y + outer.h
  );
}

/** False before the first fit establishes the baseline window. */
export function needsScene(loaded: WorldWindow | undefined, camera: CameraState): boolean {
  return loaded !== undefined && !contains(loaded, worldWindow(camera));
}

/** Coalesces a camera burst into one trailing request. */
export class Debouncer<T> {
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor(
    private readonly delayMs: number,
    private readonly fire: (value: T) => void,
  ) {}

  schedule(value: T): void {
    if (this.timer !== undefined) {
      clearTimeout(this.timer);
    }
    this.timer = setTimeout(() => {
      this.timer = undefined;
      this.fire(value);
    }, this.delayMs);
  }

  cancel(): void {
    if (this.timer !== undefined) {
      clearTimeout(this.timer);
      this.timer = undefined;
    }
  }
}
