import type { CameraState, SceneLevel } from "@tessera/protocol";
import {
  WEBVIEW_PROTOCOL_VERSION,
  parseExtensionMessage,
  type ExtensionToWebview,
  type ThemeKind,
  type WebviewToExtension,
} from "@tessera/protocol/webview";

export { parseExtensionMessage, WEBVIEW_PROTOCOL_VERSION };
export type { ExtensionToWebview, ThemeKind, WebviewToExtension };

declare global {
  interface Window {
    acquireVsCodeApi?: () => {
      postMessage(message: WebviewToExtension): void;
    };
  }
}

/** True inside VS Code; false for the standalone screenshot harness. */
export function isHosted(): boolean {
  return typeof window.acquireVsCodeApi === "function";
}

export function readyMessage(): WebviewToExtension {
  return { type: "ready", webviewProtocolVersion: WEBVIEW_PROTOCOL_VERSION };
}

export function cameraMessage(canvasId: string, camera: CameraState): WebviewToExtension {
  return { type: "camera/changed", canvasId, camera };
}

export function levelMessage(level: SceneLevel): WebviewToExtension {
  return { type: "level/changed", level };
}

/** The host injects `vscode-dark` / `vscode-light` / `vscode-high-contrast` on `<body>`. */
export function themeKindFromBody(): ThemeKind {
  if (document.body.classList.contains("vscode-high-contrast")) {
    return "hc";
  }
  if (document.body.classList.contains("vscode-light")) {
    return "light";
  }
  return "dark";
}

export function applyTheme(kind: ThemeKind): void {
  document.documentElement.dataset.theme = kind;
}
