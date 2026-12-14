import assert from "node:assert/strict";
import { test } from "node:test";

import {
  WEBVIEW_PROTOCOL_VERSION,
  parseExtensionMessage,
  parseWebviewMessage,
} from "../dist/webview.js";

const scene = {
  canvasId: "canvas_root",
  level: "module",
  nodes: [],
  edges: [],
};

test("the webview channel carries the ready version", () => {
  assert.equal(WEBVIEW_PROTOCOL_VERSION, 1);
  assert.deepEqual(parseWebviewMessage({ type: "ready", webviewProtocolVersion: 1 }), {
    type: "ready",
    webviewProtocolVersion: 1,
  });
});

test("a scene message is accepted and malformed messages are dropped", () => {
  assert.deepEqual(parseExtensionMessage({ type: "scene", scene }), { type: "scene", scene });
  assert.equal(parseExtensionMessage({ type: "scene", scene: { level: "module" } }), null);
  assert.equal(parseExtensionMessage({ type: "unknown" }), null);
  assert.equal(parseExtensionMessage(null), null);
});

test("a camera message is validated before the extension stores it", () => {
  const camera = {
    x: 1,
    y: 2,
    zoom: 1,
    dpr: 1,
    viewport: { width: 800, height: 600 },
  };
  assert.deepEqual(
    parseWebviewMessage({ type: "camera/changed", canvasId: "canvas_root", camera }),
    { type: "camera/changed", canvasId: "canvas_root", camera },
  );
  assert.equal(
    parseWebviewMessage({ type: "camera/changed", canvasId: "canvas_root", camera: {} }),
    null,
  );
});

test("theme messages accept only the three theme kinds", () => {
  const theme = { kind: "hc", tokens: {}, version: 1 };
  assert.deepEqual(parseExtensionMessage({ type: "theme/changed", theme }), {
    type: "theme/changed",
    theme,
  });
  assert.equal(
    parseExtensionMessage({ type: "theme/changed", theme: { kind: "sepia" } }),
    null,
  );
});
