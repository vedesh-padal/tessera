import assert from "node:assert/strict";
import { test } from "node:test";

import {
  architectureFileLabel,
  architectureMeta,
  aggregateOpacity,
  aggregateWidth,
  baseWireSpanOpacity,
  boundaryPoint,
  cullBaseWire,
  linkedContainerMap,
  parallelOffset,
  ribbonPoints,
  WIRE_FADE_SPAN_PX,
  WIRE_MIN_SPAN_PX,
} from "../src/aggregates.ts";

test("ribbon width and opacity follow the 04 §7.2 formulas and clamps", () => {
  assert.equal(aggregateWidth(0), 1);
  assert.equal(aggregateWidth(1), 1 + Math.log2(2) * 1.5);
  assert.ok(Math.abs(aggregateWidth(26) - (1 + Math.log2(27) * 1.5)) < 1e-9);
  assert.equal(aggregateWidth(100000), 14);
  assert.equal(aggregateOpacity(0), 0.15);
  assert.ok(Math.abs(aggregateOpacity(1) - 0.155) < 1e-9);
  assert.ok(Math.abs(aggregateOpacity(26) - 0.28) < 1e-9);
  assert.equal(aggregateOpacity(100000), 0.6);
});

test("parallel offsets are deterministic and centered for multiple kinds", () => {
  const kinds = ["imports", "calls", "references"];
  assert.equal(parallelOffset("calls", ["calls"]), 0);
  assert.equal(parallelOffset("calls", kinds), -6);
  assert.equal(parallelOffset("references", kinds), 0);
  assert.equal(parallelOffset("imports", kinds), 6);
  assert.equal(
    parallelOffset("imports", ["imports", "calls"]),
    parallelOffset("imports", ["calls", "imports"]),
  );
  assert.equal(
    parallelOffset("calls", ["imports", "calls"]),
    -parallelOffset("imports", ["calls", "imports"]),
  );
});

test("ribbon endpoints are clipped to container boundaries", () => {
  const from = { x: 0, y: 0, w: 100, h: 80 };
  const to = { x: 300, y: 0, w: 100, h: 80 };
  const start = boundaryPoint(from, { x: 350, y: 40 });
  assert.equal(start.x, 100);
  assert.ok(Math.abs(start.y - 40) < 1e-9);
  const points = ribbonPoints(from, to, 12);
  assert.deepEqual(points[0], [100, 40]);
  assert.deepEqual(points[3], [300, 40]);
  assert.notDeepEqual(ribbonPoints(from, to, 0)[1], points[1]);
});

test("base wires fade and drop below the tiny-screen-span threshold", () => {
  assert.equal(WIRE_MIN_SPAN_PX, 6);
  assert.equal(WIRE_FADE_SPAN_PX, 12);
  assert.equal(baseWireSpanOpacity(4), 0);
  assert.equal(baseWireSpanOpacity(6), 0);
  assert.equal(baseWireSpanOpacity(9), 0.5);
  assert.equal(baseWireSpanOpacity(12), 1);
  assert.equal(baseWireSpanOpacity(40), 1);

  const view = { x: 0, y: 0, zoom: 1, width: 800, height: 600 };
  const onscreen = { x: 0, y: 0, w: 100, h: 100 };
  const offscreen = { x: 2000, y: 0, w: 100, h: 100 };
  const long = [
    [10, 10],
    [50, 50],
    [150, 50],
  ];
  assert.deepEqual(cullBaseWire(long, onscreen, onscreen, view), {
    visible: true,
    opacity: 1,
  });
  const tiny = [
    [10, 10],
    [12, 10],
    [14, 10],
  ];
  assert.deepEqual(cullBaseWire(tiny, onscreen, onscreen, view), {
    visible: false,
    opacity: 0,
  });
  const fading = [
    [10, 10],
    [14, 10],
    [19, 10],
  ];
  assert.deepEqual(cullBaseWire(fading, onscreen, onscreen, view), {
    visible: true,
    opacity: 0.5,
  });
  assert.deepEqual(cullBaseWire(long, offscreen, { ...offscreen, x: 2200 }, view), {
    visible: false,
    opacity: 0,
  });
  assert.equal(cullBaseWire(long, onscreen, offscreen, view).visible, true);
});

test("architecture cards show distinct deps and pluralize files", () => {
  const linked = linkedContainerMap([
    { from: "a", to: "b", kind: "imports", count: 4, confidence: "resolved" },
    { from: "a", to: "b", kind: "calls", count: 2, confidence: "resolved" },
    { from: "b", to: "c", kind: "imports", count: 1, confidence: "resolved" },
    { from: "a", to: "a", kind: "references", count: 9, confidence: "resolved" },
  ]);
  assert.deepEqual([...linked.get("a")], ["b"]);
  assert.deepEqual([...linked.get("b")].sort(), ["a", "c"]);
  assert.equal(
    architectureMeta({ id: "a", kind: "crate", fileCount: 7 }, linked),
    "7 files · 1 dep",
  );
  assert.equal(
    architectureMeta({ id: "b", kind: "crate", fileCount: 1 }, linked),
    "1 file · 2 deps",
  );
  assert.equal(
    architectureMeta({ id: "c", kind: "crate", fileCount: 5 }, linked),
    "5 files · 1 dep",
  );
  assert.equal(
    architectureMeta({ id: "a", kind: "workspace", fileCount: 7 }, linked),
    "7 files",
  );
  assert.equal(
    architectureMeta({ id: "b", kind: "directory", fileCount: 1 }, linked),
    "1 file",
  );
  assert.equal(architectureFileLabel(1), "1 file");
  assert.equal(architectureFileLabel(7), "7 files");
});
