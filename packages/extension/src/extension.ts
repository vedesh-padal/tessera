import * as path from "node:path";

import * as vscode from "vscode";

import { PROTOCOL_VERSION } from "./engine/client.js";
import { spawnEngine, type EngineProcess } from "./engine/stdio.js";

let engine: EngineProcess | undefined;

export async function activate(context: vscode.ExtensionContext): Promise<void> {
  const status = vscode.window.createStatusBarItem(vscode.StatusBarAlignment.Left, 100);
  const output = vscode.window.createOutputChannel("Tessera");
  context.subscriptions.push(status, output);

  const show = (text: string, tooltip: string): void => {
    status.text = text;
    status.tooltip = tooltip;
    status.show();
  };

  show("$(sync~spin) Tessera: starting engine", "Tessera engine is starting");

  const binary = engineBinaryPath();
  if (!binary) {
    show(
      "$(circle-slash) Tessera: engine not found",
      "No target/debug/tessera-engine. Run `cargo build --workspace`.",
    );
    return;
  }

  try {
    engine = spawnEngine(binary);
    engine.onStderr((line) => output.appendLine(line));
    engine.onExit((code) =>
      show("$(circle-slash) Tessera: engine stopped", `Engine exited with code ${code ?? "null"}`),
    );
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
      workspaceFolders: (vscode.workspace.workspaceFolders ?? []).map((folder) => ({
        name: folder.name,
        uri: folder.uri.toString(),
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
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error);
    show("$(error) Tessera: engine failed", message);
    output.appendLine(message);
  }
}

export async function deactivate(): Promise<void> {
  const current = engine;
  engine = undefined;
  await current?.dispose();
}

function engineBinaryPath(): string | undefined {
  // shortcut: dev path only, replaced by the bundled bin/<target> before packaging
  const override = process.env.TESSERA_ENGINE_PATH;
  if (override) {
    return override;
  }
  const folder = vscode.workspace.workspaceFolders?.[0];
  if (!folder || folder.uri.scheme !== "file") {
    return undefined;
  }
  return path.join(
    folder.uri.fsPath,
    "target",
    "debug",
    process.platform === "win32" ? "tessera-engine.exe" : "tessera-engine",
  );
}
