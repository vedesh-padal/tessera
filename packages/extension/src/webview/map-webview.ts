import { existsSync, readFileSync } from "node:fs";
import * as path from "node:path";

import type { CameraState } from "@tessera/protocol";
import {
  WEBVIEW_PROTOCOL_VERSION,
  parseWebviewMessage,
  type ThemeSnapshot,
} from "@tessera/protocol/webview";
import * as vscode from "vscode";

import type { EngineProcess } from "../engine/stdio.js";
import { buildWebviewHtml, getNonce } from "./html.js";
import {
  Debouncer,
  SCENE_DEBOUNCE_MS,
  contains,
  sceneRequest,
  worldWindow,
  type WorldWindow,
} from "./scene-request.js";

interface Session {
  camera: CameraState | undefined;
  loadedWindow: WorldWindow | undefined;
  hasScene: boolean;
  generation: number;
  requestId: number;
  debouncer: Debouncer<CameraState>;
  messages: vscode.Disposable;
}

/**
 * The one place a map surface gets its HTML, CSP, scene and channel
 * (`06 §10.2`, `04 §11`). The editor panel and the retained view adapter both
 * attach a `vscode.Webview` to this session.
 */
export class MapWebview implements vscode.Disposable {
  private readonly sessions = new Map<vscode.Webview, Session>();
  private themeVersion = 1;

  constructor(
    private readonly context: vscode.ExtensionContext,
    private readonly ensureEngine: () => Promise<EngineProcess | undefined>,
    private readonly output: vscode.OutputChannel,
  ) {}

  options(): vscode.WebviewOptions {
    return {
      enableScripts: true,
      localResourceRoots: [this.root()],
    };
  }

  root(): vscode.Uri {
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

  attach(webview: vscode.Webview): vscode.Disposable {
    try {
      webview.html = this.html(webview);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      this.output.appendLine(`webview HTML: ${message}`);
      webview.html = `<html><body><p>Tessera webview is not built. Run <code>pnpm -C packages/webview build</code>.</p></body></html>`;
      return new vscode.Disposable(() => {});
    }

    const messages = webview.onDidReceiveMessage((message: unknown) => {
      void this.receive(webview, message);
    });
    const debouncer = new Debouncer<CameraState>(SCENE_DEBOUNCE_MS, () => {
      const session = this.sessions.get(webview);
      if (!session || !session.hasScene || !session.camera) {
        return;
      }
      if (session.loadedWindow && contains(session.loadedWindow, worldWindow(session.camera))) {
        return;
      }
      void this.requestScene(webview, session.camera);
    });
    this.sessions.set(webview, {
      camera: undefined,
      loadedWindow: undefined,
      hasScene: false,
      generation: 0,
      requestId: 0,
      debouncer,
      messages,
    });
    return new vscode.Disposable(() => {
      debouncer.cancel();
      messages.dispose();
      this.sessions.delete(webview);
    });
  }

  refreshTheme(): void {
    this.themeVersion += 1;
    for (const webview of this.sessions.keys()) {
      this.postTheme(webview);
    }
  }

  dispose(): void {
    for (const session of this.sessions.values()) {
      session.debouncer.cancel();
      session.messages.dispose();
    }
    this.sessions.clear();
  }

  private async receive(webview: vscode.Webview, value: unknown): Promise<void> {
    const message = parseWebviewMessage(value);
    if (!message) {
      this.output.appendLine(`ignored webview message: ${JSON.stringify(value)}`);
      return;
    }

    const session = this.sessions.get(webview);
    if (!session) {
      return;
    }

    if (message.type === "camera/changed") {
      session.camera = message.camera;
      if (!session.hasScene) {
        return;
      }
      const window = worldWindow(message.camera);
      if (!session.loadedWindow) {
        session.loadedWindow = window;
        return;
      }
      if (contains(session.loadedWindow, window)) {
        session.debouncer.cancel();
        return;
      }
      session.debouncer.schedule(message.camera);
      return;
    }

    if (message.webviewProtocolVersion !== WEBVIEW_PROTOCOL_VERSION) {
      void vscode.window.showErrorMessage(
        `Tessera: webview protocol ${message.webviewProtocolVersion} is not ${WEBVIEW_PROTOCOL_VERSION}; reload the window.`,
      );
      return;
    }

    session.generation += 1;
    session.hasScene = false;
    session.loadedWindow = undefined;
    session.camera = undefined;
    session.debouncer.cancel();

    this.postTheme(webview);
    await this.requestScene(webview, undefined);
  }

  private async requestScene(
    webview: vscode.Webview,
    camera: CameraState | undefined,
  ): Promise<void> {
    const session = this.sessions.get(webview);
    if (!session) {
      return;
    }
    const generation = session.generation;
    const requestId = ++session.requestId;
    const engine = await this.ensureEngine();
    if (!engine) {
      return;
    }
    try {
      const scene = await engine.client.scene(sceneRequest(camera));
      const current = this.sessions.get(webview);
      if (!current || current.generation !== generation || current.requestId !== requestId) {
        return;
      }
      current.hasScene = true;
      current.loadedWindow = camera
        ? worldWindow(camera)
        : current.camera
          ? worldWindow(current.camera)
          : undefined;
      await webview.postMessage({ type: "scene", scene });
    } catch (error) {
      const text = error instanceof Error ? error.message : String(error);
      this.output.appendLine(`layout/scene: ${text}`);
      void vscode.window.showErrorMessage(`Tessera: ${text}`);
    }
  }

  private postTheme(webview: vscode.Webview): void {
    const theme: ThemeSnapshot = {
      kind: themeKind(vscode.window.activeColorTheme.kind),
      tokens: {},
      version: this.themeVersion,
    };
    void webview.postMessage({ type: "theme/changed", theme });
  }

  private html(webview: vscode.Webview): string {
    const root = this.root();
    const index = readFileSync(path.join(root.fsPath, "index.html"), "utf8");
    return buildWebviewHtml(index, {
      cspSource: webview.cspSource,
      nonce: getNonce(),
      assetUri: (relativePath) =>
        webview.asWebviewUri(vscode.Uri.joinPath(root, relativePath)).toString(),
    });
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
