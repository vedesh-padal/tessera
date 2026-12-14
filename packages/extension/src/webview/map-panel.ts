import * as vscode from "vscode";

import { MapWebview } from "./map-webview.js";

/** One editor-tab map; repeated opens reveal the same panel (`01 §3.1`, `04 §11`). */
export class MapPanel implements vscode.Disposable {
  private panel: vscode.WebviewPanel | undefined;
  private attachment: vscode.Disposable | undefined;

  constructor(
    private readonly webview: MapWebview,
    private readonly extensionUri: vscode.Uri,
  ) {}

  reveal(): void {
    if (this.panel) {
      this.panel.reveal(vscode.ViewColumn.Active);
      return;
    }

    this.panel = vscode.window.createWebviewPanel(
      "tessera.map",
      "Tessera — Map",
      vscode.ViewColumn.Active,
      {
        ...this.webview.options(),
        retainContextWhenHidden: false,
      },
    );
    this.panel.iconPath = vscode.Uri.joinPath(this.extensionUri, "media", "tessera.svg");
    this.attachment = this.webview.attach(this.panel.webview);
    this.panel.onDidDispose(() => {
      this.attachment?.dispose();
      this.attachment = undefined;
      this.panel = undefined;
    });
  }

  dispose(): void {
    this.panel?.dispose();
    this.panel = undefined;
    this.attachment = undefined;
  }
}
