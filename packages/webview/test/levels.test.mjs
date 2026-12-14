import assert from "node:assert/strict";
import { test } from "node:test";

import {
  LEVEL_ANCHORS,
  anchorForLevel,
  cameraAtAnchor,
  levelForZoom,
} from "../src/levels.ts";

test("levelForZoom maps bands and boundaries without hysteresis jumps", () => {
  assert.equal(levelForZoom(0.11, "architecture"), "architecture");
  assert.equal(levelForZoom(0.2701, "architecture"), "package");
  assert.equal(levelForZoom(0.5701, "package"), "module");
  assert.equal(levelForZoom(1.1201, "module"), "code");
  assert.equal(levelForZoom(0.5299, "module"), "package");
  assert.equal(levelForZoom(0.2299, "package"), "architecture");
  assert.equal(levelForZoom(1.0799, "code"), "module");
});

test("levelForZoom keeps the current band inside each hysteresis collar", () => {
  // architecture <-> package boundary 0.25 ± 0.02
  assert.equal(levelForZoom(0.25, "architecture"), "architecture");
  assert.equal(levelForZoom(0.26, "architecture"), "architecture");
  assert.equal(levelForZoom(0.2701, "architecture"), "package");
  assert.equal(levelForZoom(0.24, "package"), "package");
  assert.equal(levelForZoom(0.23, "package"), "package");
  assert.equal(levelForZoom(0.2299, "package"), "architecture");
  // package <-> module boundary 0.55 ± 0.02
  assert.equal(levelForZoom(0.56, "package"), "package");
  assert.equal(levelForZoom(0.5701, "package"), "module");
  assert.equal(levelForZoom(0.54, "module"), "module");
  assert.equal(levelForZoom(0.5299, "module"), "package");
  // module <-> code boundary 1.10 ± 0.02
  assert.equal(levelForZoom(1.11, "module"), "module");
  assert.equal(levelForZoom(1.1201, "module"), "code");
  assert.equal(levelForZoom(1.09, "code"), "code");
  assert.equal(levelForZoom(1.0799, "code"), "module");
});

test("level anchors and cameraAtAnchor preserve the viewport centre", () => {
  assert.deepEqual(LEVEL_ANCHORS, {
    architecture: 0.12,
    package: 0.40,
    module: 1.00,
    code: 1.60,
  });
  assert.equal(anchorForLevel("package"), 0.40);
  assert.deepEqual(cameraAtAnchor({ x: 120, y: 80 }, "architecture"), {
    x: 120,
    y: 80,
    zoom: 0.12,
  });
});
