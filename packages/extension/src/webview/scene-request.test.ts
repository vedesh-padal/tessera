import assert from "node:assert/strict";
import { test } from "node:test";

import type { CameraState } from "@tessera/protocol";

import {
  Debouncer,
  SCENE_MARGIN,
  contains,
  needsScene,
  sceneRequest,
  worldWindow,
} from "./scene-request.js";

function camera(x: number, y = 0): CameraState {
  return {
    x,
    y,
    zoom: 1,
    viewport: { width: 800, height: 600 },
    dpr: 1,
  };
}

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

test("the first request omits the camera and the level", () => {
  const request = sceneRequest();
  assert.equal(request.canvasId, "canvas_root");
  assert.equal(request.margin, SCENE_MARGIN);
  assert.ok(!("camera" in request), "the first request must let the engine return the whole scene");
  assert.ok(!("level" in request), "the first request lets the engine choose Module");

  const later = sceneRequest(camera(10, 20), "package");
  assert.deepEqual(later.camera, camera(10, 20));
  assert.equal(later.level, "package");
  const levelOnly = sceneRequest(undefined, "architecture");
  assert.equal(levelOnly.level, "architecture");
  assert.ok(!("camera" in levelOnly));
});

test("the world window is the viewport plus the prefetch margin", () => {
  assert.deepEqual(worldWindow(camera(0)), { x: -600, y: -500, w: 1200, h: 1000 });
});

test("containment decides whether a filtered request is needed", () => {
  const loaded = worldWindow(camera(0));
  assert.equal(contains(loaded, { x: -100, y: -100, w: 200, h: 200 }), true);
  assert.equal(contains(loaded, { x: -700, y: 0, w: 100, h: 100 }), false);
  assert.equal(needsScene(undefined, camera(0)), false);
  assert.equal(needsScene(loaded, camera(0)), false);
  assert.equal(needsScene(loaded, camera(700)), true);
});

test("a camera burst fires one debounced request with the latest camera", async () => {
  const fired: CameraState[] = [];
  const debouncer = new Debouncer<CameraState>(20, (value) => fired.push(value));

  for (let index = 0; index < 5; index += 1) {
    debouncer.schedule(camera(index * 100));
  }
  await delay(60);

  assert.equal(fired.length, 1, "the burst collapses to one request");
  assert.equal(fired[0].x, 400, "the latest camera wins");
});

test("cancel drops a pending debounced request", async () => {
  let calls = 0;
  const debouncer = new Debouncer<CameraState>(20, () => {
    calls += 1;
  });

  debouncer.schedule(camera(0));
  debouncer.cancel();
  await delay(40);

  assert.equal(calls, 0);
});
