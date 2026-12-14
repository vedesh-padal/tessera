import { existsSync, readFileSync } from "node:fs";
import * as path from "node:path";

import type { CameraState, SceneRequest } from "@tessera/protocol";
import {
  WEBVIEW_PROTOCOL_VERSION,
  parseWebviewMessage,
  type ThemeSnapshot,
} from "@tessera/protocol/webview";
import * as vscode from "vscode";

import type { EngineProcess } from "../engine/stdio.js";
import { buildWebviewHtml, getNonce } from "./html.js";

const DEFAULT_CAMERA: CameraState = {
  x: 0,
  y: 0,
  zoom: 1,
  viewport: { width: 1280, height: 800 },
  dpr: 1,
};

/** Owns one sidebar map: HTML, the `06 §10.2` channel, and the scene request. */
export class MapViewProvider implements vscode.WebviewViewProvider, vscode.Disposable {
  private view: vscode.WebviewView | undefined;
  private camera: CameraState | undefined;
  private themeVersion = 1;

  constructor(
    private readonly context: vscode.ExtensionContext,
    private readonly ensureEngine: () => Promise<EngineProcess | undefined>,
    private readonly output: vscode.OutputChannel,
  ) {}

  resolveWebviewView(view: vscode.WebviewView): void {
    this.view = view;
    const root = this.webviewRoot();
    view.webview.options = {
      enableScripts: true,
      localResourceRoots: [root],
    };

    try {
      view.webview.html = this.html(view.webview, root);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      this.output.appendLine(`webview HTML: ${message}`);
      view.webview.html = `<html><body><p>Tessera webview is not built. Run <code>pnpm -C packages/webview build</code>.</p></body></html>`;
      return;
    }

    const messages = view.webview.onDidReceiveMessage((message: unknown) => {
      void this.receive(view, message);
    });
    view.onDidDispose(() => {
      messages.dispose();
      if (this.view === view) {
        this.view = undefined;
      }
    });
  }

  refreshTheme(): void {
    this.themeVersion += 1;
    if (this.view) {
      this.postTheme(this.view.webview);
    }
  }

  dispose(): void {
    this.view = undefined;
  }

  private async receive(view: vscode.WebviewView, value: unknown): Promise<void> {
    const message = parseWebviewMessage(value);
    if (!message) {
      this.output.appendLine(`ignored webview message: ${JSON.stringify(value)}`);
      return;
    }

    if (message.type === "camera/changed") {
      this.camera = message.camera;
      return;
    }

    if (message.webviewProtocolVersion !== WEBVIEW_PROTOCOL_VERSION) {
      void vscode.window.showErrorMessage(
        `Tessera: webview protocol ${message.webviewProtocolVersion} is not ${WEBVIEW_PROTOCOL_VERSION}; reload the window.`,
      );
      return;
    }

    this.postTheme(view.webview);
    const engine = await this.ensureEngine();
    if (!engine) {
      return;
    }
    try {
      const scene = await engine.client.scene(this.sceneRequest());
      await view.webview.postMessage({ type: "scene", scene });
    } catch (error) {
      const text = error instanceof Error ? error.message : String(error);
      this.output.appendLine(`layout/scene: ${text}`);
      void vscode.window.showErrorMessage(`Tessera: ${text}`);
    }
  }

  private sceneRequest(): SceneRequest {
    return {
      canvasId: "canvas_root",
      camera: this.camera ?? DEFAULT_CAMERA,
      level: "module",
      filters: {
        kinds: null,
        edgeKinds: [],
        visibility: "all",
        languages: [],
        tests: true,
        external: true,
        diff: "all",
        heatmap: "none",
      },
      margin: 200,
    };
  }

  private postTheme(webview: vscode.Webview): void {
    const theme: ThemeSnapshot = {
      kind: themeKind(vscode.window.activeColorTheme.kind),
      tokens: {},
      version: this.themeVersion,
    };
    void webview.postMessage({ type: "theme/changed", theme });
  }

  private html(webview: vscode.Webview, root: vscode.Uri): string {
    const index = readFileSync(path.join(root.fsPath, "index.html"), "utf8");
    return buildWebviewHtml(index, {
      cspSource: webview.cspSource,
      nonce: getNonce(),
      assetUri: (relativePath) =>
        webview.asWebviewUri(vscode.Uri.joinPath(root, relativePath)).toString(),
    });
  }

  /** Dev: `../webview/dist`. Packaged: `media/webview` (copied before packaging). */
  private webviewRoot(): vscode.Uri {
    if (this.context.extensionMode !== vscode.ExtensionMode.Production) {
      const dev = vscode.Uri.file(
        path.resolve(this.context.extensionUri.fsPath, "..", "webview", "dist"),
      );
      if (existsSync(dev.fsPath)) {
        return dev;
      }
    }
    // shortcut: packaging must copy packages/webview/dist to media/webview.
    return vscode.Uri.joinPath(this.context.extensionUri, "media", "webview");
  }
}

function themeKind(kind: vscode.ColorThemeKind): ThemeSnapshot["kind"] {
  switch (kind) {
    case vscode.ColorThemeKind.Light:
      return "light";
    case vscode.ColorThemeKind.HighContrast:
    case vscode.ColorThemeKind.HighContrastLight:
      return "hc";
    default:
      return "dark";
  }
}
