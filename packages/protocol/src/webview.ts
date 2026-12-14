/**
 * Webview channel types (`06 §10.2`).
 *
 * Hand-written on purpose: the engine schema is generated from `tess-protocol`,
 * while this second, separate channel has no Rust source. Keep it in sync with
 * the union in `06 §10.2` until a schema for it lands.
 */

import type { CameraState, GraphScene, SceneLevel } from "./index.js";

export const WEBVIEW_PROTOCOL_VERSION = 1;

export type ThemeKind = "light" | "dark" | "hc";

export interface ThemeSnapshot {
  kind: ThemeKind;
  tokens: Record<string, string>;
  version: number;
}

export type WebviewToExtension =
  | { type: "ready"; webviewProtocolVersion: number }
  | { type: "camera/changed"; canvasId: string; camera: CameraState }
  | { type: "level/changed"; level: SceneLevel };

export type ExtensionToWebview =
  | { type: "scene"; scene: GraphScene }
  | { type: "theme/changed"; theme: ThemeSnapshot };

export function parseWebviewMessage(value: unknown): WebviewToExtension | null {
  if (!value || typeof value !== "object") {
    return null;
  }
  const message = value as Record<string, unknown>;
  if (message.type === "ready") {
    return typeof message.webviewProtocolVersion === "number"
      ? (message as WebviewToExtension)
      : null;
  }
  if (message.type === "camera/changed") {
    if (typeof message.canvasId !== "string" || !isCamera(message.camera)) {
      return null;
    }
    return message as WebviewToExtension;
  }
  if (message.type === "level/changed") {
    return isSceneLevel(message.level) ? (message as WebviewToExtension) : null;
  }
  return null;
}

export function isSceneLevel(value: unknown): value is SceneLevel {
  return (
    value === "architecture" ||
    value === "package" ||
    value === "module" ||
    value === "code"
  );
}

export function parseExtensionMessage(value: unknown): ExtensionToWebview | null {
  if (!value || typeof value !== "object") {
    return null;
  }
  const message = value as Record<string, unknown>;
  if (message.type === "scene") {
    return isScene(message.scene) ? (message as ExtensionToWebview) : null;
  }
  if (message.type === "theme/changed") {
    return isTheme(message.theme) ? (message as ExtensionToWebview) : null;
  }
  return null;
}

function isScene(value: unknown): value is GraphScene {
  if (!value || typeof value !== "object") {
    return false;
  }
  const scene = value as Partial<GraphScene>;
  return (
    typeof scene.canvasId === "string" &&
    isSceneLevel(scene.level) &&
    Array.isArray(scene.nodes) &&
    Array.isArray(scene.edges)
  );
}

function isTheme(value: unknown): value is ThemeSnapshot {
  if (!value || typeof value !== "object") {
    return false;
  }
  const kind = (value as { kind?: unknown }).kind;
  return kind === "light" || kind === "dark" || kind === "hc";
}

function isCamera(value: unknown): value is CameraState {
  if (!value || typeof value !== "object") {
    return false;
  }
  const camera = value as Partial<CameraState>;
  const viewport = camera.viewport;
  return (
    typeof camera.x === "number" &&
    typeof camera.y === "number" &&
    typeof camera.zoom === "number" &&
    typeof camera.dpr === "number" &&
    Boolean(viewport) &&
    typeof viewport?.width === "number" &&
    typeof viewport?.height === "number"
  );
}
