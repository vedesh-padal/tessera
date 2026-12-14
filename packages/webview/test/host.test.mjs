import assert from "node:assert/strict";
import { test } from "node:test";

import {
  cameraMessage,
  parseExtensionMessage,
  readyMessage,
  WEBVIEW_PROTOCOL_VERSION,
} from "../src/host.ts";

const scene = {
  canvasId: "canvas_root",
  level: "module",
  nodes: [],
  edges: [],
};

test("the hosted webview announces itself with the channel version", () => {
  assert.deepEqual(readyMessage(), {
    type: "ready",
    webviewProtocolVersion: WEBVIEW_PROTOCOL_VERSION,
  });
});

test("the hosted webview accepts a scene and drops malformed messages", () => {
  assert.deepEqual(parseExtensionMessage({ type: "scene", scene }), { type: "scene", scene });
  assert.equal(parseExtensionMessage({ type: "scene" }), null);
  assert.equal(parseExtensionMessage({ type: "camera/changed" }), null);
  assert.equal(parseExtensionMessage({ type: "nope" }), null);
});

test("the hosted webview accepts a theme change for the three kinds", () => {
  const theme = { kind: "light", tokens: {}, version: 2 };
  assert.deepEqual(parseExtensionMessage({ type: "theme/changed", theme }), {
    type: "theme/changed",
    theme,
  });
  assert.equal(
    parseExtensionMessage({ type: "theme/changed", theme: { kind: "solarized" } }),
    null,
  );
});

test("camera messages carry the canvas and camera", () => {
  const camera = {
    x: 12,
    y: 34,
    zoom: 0.8,
    dpr: 2,
    viewport: { width: 900, height: 700 },
  };
  assert.deepEqual(cameraMessage("canvas_root", camera), {
    type: "camera/changed",
    canvasId: "canvas_root",
    camera,
  });
});
