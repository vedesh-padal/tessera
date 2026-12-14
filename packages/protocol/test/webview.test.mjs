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

test("a scene message is accepted for all four levels and malformed messages are dropped", () => {
  for (const level of ["architecture", "package", "module", "code"]) {
    const payload = { ...scene, level };
    assert.deepEqual(parseExtensionMessage({ type: "scene", scene: payload }), {
      type: "scene",
      scene: payload,
    });
  }
  assert.equal(parseExtensionMessage({ type: "scene", scene: { level: "module" } }), null);
  assert.equal(parseExtensionMessage({ type: "scene", scene: { ...scene, level: "nope" } }), null);
  assert.equal(parseExtensionMessage({ type: "unknown" }), null);
  assert.equal(parseExtensionMessage(null), null);
});

test("level/changed accepts only the four scene levels", () => {
  for (const level of ["architecture", "package", "module", "code"]) {
    assert.deepEqual(parseWebviewMessage({ type: "level/changed", level }), {
      type: "level/changed",
      level,
    });
  }
  assert.equal(parseWebviewMessage({ type: "level/changed", level: "detail" }), null);
  assert.equal(parseWebviewMessage({ type: "level/changed" }), null);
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
