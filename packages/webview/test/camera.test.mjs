import assert from "node:assert/strict";
import { test } from "node:test";

import { cameraFromState, clampZoom, fitCamera, screenToWorld, zoomAt } from "../src/camera.ts";

const extent = { x: 10, y: 20, w: 200, h: 100 };
const viewport = { width: 1280, height: 800 };

test("fitCamera frames the extent inside the padded viewport", () => {
  const camera = fitCamera(extent, viewport, 40);
  const left = extent.x * camera.zoom + camera.x;
  const top = extent.y * camera.zoom + camera.y;
  const right = (extent.x + extent.w) * camera.zoom + camera.x;
  const bottom = (extent.y + extent.h) * camera.zoom + camera.y;

  assert.ok(left >= 39.999, `left ${left} is outside the padding`);
  assert.ok(top >= 39.999, `top ${top} is outside the padding`);
  assert.ok(right <= 1240.001, `right ${right} is outside the padding`);
  assert.ok(bottom <= 760.001, `bottom ${bottom} is outside the padding`);
  assert.ok(camera.zoom > 0 && camera.zoom <= 3);
});

test("zoomAt keeps the world point under the cursor fixed", () => {
  const camera = { x: 120, y: 80, zoom: 0.8 };
  const before = screenToWorld(camera, 640, 400);
  const zoomed = zoomAt(camera, 640, 400, 1.5);
  const after = screenToWorld(zoomed, 640, 400);

  assert.ok(Math.abs(before.x - after.x) < 1e-9, `x drifted ${before.x} → ${after.x}`);
  assert.ok(Math.abs(before.y - after.y) < 1e-9, `y drifted ${before.y} → ${after.y}`);
  assert.ok(zoomed.zoom > camera.zoom);
});

test("cameraFromState keeps the world centre under the viewport centre", () => {
  const camera = cameraFromState({ x: 120, y: 80, zoom: 0.8 }, viewport);
  const centre = screenToWorld(camera, viewport.width / 2, viewport.height / 2);

  assert.ok(Math.abs(centre.x - 120) < 1e-9);
  assert.ok(Math.abs(centre.y - 80) < 1e-9);
  assert.equal(camera.zoom, 0.8);
});

test("the camera clamps to the 0.05–3.0 range", () => {
  assert.equal(clampZoom(0.001), 0.05);
  assert.equal(clampZoom(99), 3);
  assert.equal(zoomAt(fitCamera(extent, viewport), 0, 0, 1e6).zoom, 3);
  assert.equal(zoomAt(fitCamera(extent, viewport), 0, 0, 1e-6).zoom, 0.05);
});
