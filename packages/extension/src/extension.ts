import { existsSync } from "node:fs";
import * as path from "node:path";

import * as vscode from "vscode";

import { PROTOCOL_VERSION } from "./engine/client.js";
import { progressStatus, readyStatus } from "./engine/index.js";
import { spawnEngine, type EngineProcess } from "./engine/stdio.js";
import { MapPanel } from "./webview/map-panel.js";
import { MapWebview } from "./webview/map-webview.js";
import { StubTreeProvider } from "./webview/stub-tree.js";
import { STUB_VIEWS } from "./webview/stub-views.js";

let engine: EngineProcess | undefined;
let enginePromise: Promise<EngineProcess | undefined> | undefined;

export async function activate(context: vscode.ExtensionContext): Promise<void> {
  const status = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 100);
  const output = vscode.window.createOutputChannel("Tessera");
  context.subscriptions.push(status, output);

  const show = (text: string, tooltip: string): void => {
    status.text = text;
    status.tooltip = tooltip;
    status.show();
  };

  const ensureEngine = (): Promise<EngineProcess | undefined> => {
    enginePromise ??= startEngine(context, show, output).then((process) => {
      if (!process) {
        enginePromise = undefined;
      }
      return process;
    });
    return enginePromise;
  };

  const webview = new MapWebview(context, ensureEngine, output, {
    progress(progress) {
      const status = progressStatus(progress);
      show(status.text, status.tooltip);
    },
    ready(ready) {
      const status = readyStatus(ready);
      show(status.text, status.tooltip);
    },
    failed(message) {
      show("$(error) Tessera: index failed", message);
    },
  });
  const panel = new MapPanel(webview, context.extensionUri);
  context.subscriptions.push(
    webview,
    panel,
    vscode.window.onDidChangeActiveColorTheme(() => webview.refreshTheme()),
    vscode.commands.registerCommand("tessera.openMap", () => panel.reveal()),
    ...STUB_VIEWS.map((view) =>
      vscode.window.registerTreeDataProvider(view.id, new StubTreeProvider(view)),
    ),
  );
}

export async function deactivate(): Promise<void> {
  const current = engine;
  engine = undefined;
  enginePromise = undefined;
  await current?.dispose();
}

async function startEngine(
  context: vscode.ExtensionContext,
  show: (text: string, tooltip: string) => void,
  output: vscode.OutputChannel,
): Promise<EngineProcess | undefined> {
  show("$(sync~spin) Tessera: starting engine", "Tessera engine is starting");

  const binary = engineBinaryPath();
  if (!binary) {
    show(
      "$(circle-slash) Tessera: engine not found",
      "No target/debug/tessera-engine. Run `cargo build --workspace`.",
    );
    return undefined;
  }

  const folder = vscode.workspace.workspaceFolders?.[0];
  if (!folder || folder.uri.scheme !== "file") {
    show("$(circle-slash) Tessera: open a folder", "Tessera needs a file workspace");
    return undefined;
  }

  try {
    engine = spawnEngine(binary);
    engine.onStderr((line) => output.appendLine(line));
    engine.onExit((code) => {
      show(
        "$(circle-slash) Tessera: engine stopped",
        `Engine exited with code ${code ?? "null"}`,
      );
    });
    engine.onError((error) => {
      show("$(error) Tessera: engine failed", error.message);
      output.appendLine(error.message);
    });

    const result = await engine.client.initialize({
      protocolVersion: PROTOCOL_VERSION,
      clientInfo: {
        name: "tessera",
        version: String(context.extension.packageJSON.version),
      },
      workspaceFolders: (vscode.workspace.workspaceFolders ?? []).map((item) => ({
        name: item.name,
        uri: item.uri.toString(),
      })),
      capabilities: { webview: true, lm: true, git: true },
      settings: {},
    });

    engine.client.initialized();
    show(
      `$(check) Tessera: engine ${result.engineVersion}`,
      `Protocol ${result.protocolVersion}, cache ${result.cache.state}`,
    );
    output.appendLine(`engine ${result.engineVersion} ready (protocol ${result.protocolVersion})`);
    return engine;
  } catch (error) {
    const current = engine;
    engine = undefined;
    await current?.dispose();
    const message = error instanceof Error ? error.message : String(error);
    show("$(error) Tessera: engine failed", message);
    output.appendLine(message);
    return undefined;
  }
}

function engineBinaryPath(): string | undefined {
  // shortcut: dev path only; replace with the bundled bin/<target> before packaging.
  const override = process.env.TESSERA_ENGINE_PATH;
  if (override) {
    return override;
  }
  const folder = vscode.workspace.workspaceFolders?.[0];
  if (!folder || folder.uri.scheme !== "file") {
    return undefined;
  }
  const name = process.platform === "win32" ? "tessera-engine.exe" : "tessera-engine";
  let current = folder.uri.fsPath;
  for (let depth = 0; depth < 8; depth += 1) {
    const candidate = path.join(current, "target", "debug", name);
    if (existsSync(candidate)) {
      return candidate;
    }
    const parent = path.dirname(current);
    if (parent === current) {
      break;
    }
    current = parent;
  }
  return undefined;
}
