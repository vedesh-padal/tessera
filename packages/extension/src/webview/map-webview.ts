import { existsSync, readFileSync } from "node:fs";
import * as path from "node:path";

import type { CameraState, IndexProgress, IndexReady, SceneLevel } from "@tessera/protocol";
import {
  WEBVIEW_PROTOCOL_VERSION,
  parseWebviewMessage,
  type ThemeSnapshot,
} from "@tessera/protocol/webview";
import * as vscode from "vscode";

import type { EngineClient } from "../engine/client.js";
import { parseIndexProgress, parseIndexReady } from "../engine/index.js";
import type { EngineProcess } from "../engine/stdio.js";
import { buildWebviewHtml, getNonce } from "./html.js";
import { applyLevelChange } from "./level-change.js";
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
  level: SceneLevel | undefined;
  loadedWindow: WorldWindow | undefined;
  hasScene: boolean;
  generation: number;
  requestId: number;
  debouncer: Debouncer<CameraState>;
  messages: vscode.Disposable;
  awaitingIndex: boolean;
  indexJobId: string | undefined;
  indexClient: EngineClient | undefined;
}

/** Status sinks for the extension's index progress. */
export interface IndexEvents {
  progress(progress: IndexProgress): void;
  ready(ready: IndexReady): void;
  failed(message: string): void;
}

/**
 * The one place a map surface gets its HTML, CSP, scene and channel
 * (`06 §10.2`, `04 §11`). The editor panel and the retained view adapter both
 * attach a `vscode.Webview` to this session.
 */
export class MapWebview implements vscode.Disposable {
  private readonly sessions = new Map<vscode.Webview, Session>();
  private readonly readyByClient = new WeakMap<EngineClient, IndexReady>();
  private readonly watchedClients = new WeakSet<EngineClient>();
  private themeVersion = 1;

  constructor(
    private readonly context: vscode.ExtensionContext,
    private readonly ensureEngine: () => Promise<EngineProcess | undefined>,
    private readonly output: vscode.OutputChannel,
    private readonly indexEvents: IndexEvents,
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
      void this.requestScene(webview, session.camera, session.level);
    });
    this.sessions.set(webview, {
      camera: undefined,
      level: undefined,
      loadedWindow: undefined,
      hasScene: false,
      generation: 0,
      requestId: 0,
      debouncer,
      messages,
      awaitingIndex: false,
      indexJobId: undefined,
      indexClient: undefined,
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

    if (message.type === "level/changed") {
      session.debouncer.cancel();
      const change = applyLevelChange(session, message.level);
      if (change.request) {
        await this.requestScene(webview, change.request.camera, change.request.level);
      }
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
    session.level = undefined;
    session.awaitingIndex = false;
    session.indexJobId = undefined;
    session.indexClient = undefined;
    session.debouncer.cancel();

    this.postTheme(webview);
    await this.startIndex(webview, session);
  }

  private watchEngine(engine: EngineProcess): void {
    const client = engine.client;
    if (this.watchedClients.has(client)) {
      return;
    }
    this.watchedClients.add(client);
    client.onNotification((method, params) => {
      if (method === "index/progress") {
        const progress = parseIndexProgress(params);
        if (!progress) {
          this.output.appendLine(`ignored index/progress: ${JSON.stringify(params)}`);
          return;
        }
        this.output.appendLine(
          `index ${progress.stage} ${progress.current}/${progress.total}${progress.message ? `: ${progress.message}` : ""}`,
        );
        this.indexEvents.progress(progress);
        return;
      }
      if (method === "index/ready") {
        const ready = parseIndexReady(params);
        if (!ready) {
          this.output.appendLine(`ignored index/ready: ${JSON.stringify(params)}`);
          return;
        }
        this.readyByClient.set(client, ready);
        this.indexEvents.ready(ready);
        this.onIndexReady(client);
      }
    });
  }

  // shortcut: one full index per engine and status-bar progress only; no
  // watchers, incremental re-index or webview progress message yet.
  private async startIndex(webview: vscode.Webview, session: Session): Promise<void> {
    const generation = session.generation;
    const engine = await this.ensureEngine();
    const current = this.sessions.get(webview);
    if (!engine || !current || current.generation !== generation) {
      return;
    }
    this.watchEngine(engine);
    current.indexClient = engine.client;
    current.awaitingIndex = true;
    try {
      const { jobId } = await engine.client.indexStart("auto");
      const after = this.sessions.get(webview);
      if (!after || after.generation !== generation) {
        return;
      }
      after.indexJobId = jobId;
      if (after.awaitingIndex && this.readyByClient.has(engine.client)) {
        after.awaitingIndex = false;
        await this.requestScene(webview, undefined, undefined);
      }
    } catch (error) {
      const after = this.sessions.get(webview);
      if (after && after.generation === generation) {
        after.awaitingIndex = false;
      }
      const text = error instanceof Error ? error.message : String(error);
      this.output.appendLine(`index/start: ${text}`);
      this.indexEvents.failed(text);
      void vscode.window.showErrorMessage(`Tessera: ${text}`);
    }
  }

  private onIndexReady(client: EngineClient): void {
    for (const [webview, session] of this.sessions) {
      if (!session.awaitingIndex || session.indexClient !== client) {
        continue;
      }
      session.awaitingIndex = false;
      void this.requestScene(webview, undefined, undefined);
    }
  }

  private async requestScene(
    webview: vscode.Webview,
    camera: CameraState | undefined,
    level: SceneLevel | undefined,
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
      const scene = await engine.client.scene(sceneRequest(camera, level));
      const current = this.sessions.get(webview);
      if (!current || current.generation !== generation || current.requestId !== requestId) {
        return;
      }
      current.hasScene = true;
      current.level = scene.level;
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
