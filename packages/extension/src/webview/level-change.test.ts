import assert from "node:assert/strict";
import { test } from "node:test";

import type { CameraState } from "@tessera/protocol";

import { applyLevelChange, type LevelSessionState } from "./level-change.js";

const camera: CameraState = {
  x: 10,
  y: 20,
  zoom: 0.4,
  viewport: { width: 800, height: 600 },
  dpr: 1,
};

test("a level change with a scene and camera requests the new level immediately", () => {
  const state: LevelSessionState = { level: "module", camera, hasScene: true };
  assert.deepEqual(applyLevelChange(state, "package"), {
    changed: true,
    request: { camera, level: "package" },
  });
  assert.equal(state.level, "package");
});

test("a repeated level change is a no-op", () => {
  const state: LevelSessionState = { level: "module", camera, hasScene: true };
  assert.deepEqual(applyLevelChange(state, "module"), { changed: false });
});

test("a level change before the first scene stores the level without requesting", () => {
  const state: LevelSessionState = { level: undefined, camera: undefined, hasScene: false };
  assert.deepEqual(applyLevelChange(state, "architecture"), { changed: true });
  assert.equal(state.level, "architecture");
});
