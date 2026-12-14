/** Camera math shared by the renderer and its tests (`04 §2`, §9.2). */

export interface Viewport {
  width: number;
  height: number;
}

export interface Extent {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** World → screen translation and scale. */
export interface Camera {
  x: number;
  y: number;
  zoom: number;
}

export const MIN_ZOOM = 0.05;
export const MAX_ZOOM = 3.0;

export function clampZoom(zoom: number): number {
  return Math.min(MAX_ZOOM, Math.max(MIN_ZOOM, zoom));
}

/** Fits `extent` inside `viewport`, leaving `padding` screen pixels on each side. */
export function fitCamera(extent: Extent, viewport: Viewport, padding = 40): Camera {
  const width = Math.max(extent.w, 1);
  const height = Math.max(extent.h, 1);
  const zoom = clampZoom(
    Math.min(
      (viewport.width - padding * 2) / width,
      (viewport.height - padding * 2) / height,
    ),
  );
  return {
    zoom,
    x: (viewport.width - extent.w * zoom) / 2 - extent.x * zoom,
    y: (viewport.height - extent.h * zoom) / 2 - extent.y * zoom,
  };
}

export function screenToWorld(camera: Camera, px: number, py: number): { x: number; y: number } {
  return { x: (px - camera.x) / camera.zoom, y: (py - camera.y) / camera.zoom };
}

/** Rebuilds the renderer camera from a world-centre `CameraState` (`04 §2`). */
export function cameraFromState(
  state: { x: number; y: number; zoom: number },
  viewport: Viewport,
): Camera {
  const zoom = clampZoom(state.zoom);
  return {
    zoom,
    x: viewport.width / 2 - state.x * zoom,
    y: viewport.height / 2 - state.y * zoom,
  };
}

/** Zooms around a screen point, keeping the world point under it fixed. */
export function zoomAt(camera: Camera, px: number, py: number, factor: number): Camera {
  const zoom = clampZoom(camera.zoom * factor);
  const world = screenToWorld(camera, px, py);
  return { zoom, x: px - world.x * zoom, y: py - world.y * zoom };
}
