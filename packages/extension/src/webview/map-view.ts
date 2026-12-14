import * as vscode from "vscode";

import { MapWebview } from "./map-webview.js";

/**
 * A thin view adapter over the same `MapWebview` session as the editor panel.
 * TASK-039 removes the sidebar `tessera.map` contribution; this class stays as
 * the seam for a future map view so both surfaces cannot drift in CSP or HTML.
 */
export class MapViewProvider implements vscode.WebviewViewProvider {
  private attachment: vscode.Disposable | undefined;

  constructor(private readonly webview: MapWebview) {}

  resolveWebviewView(view: vscode.WebviewView): void {
    view.webview.options = this.webview.options();
    this.attachment?.dispose();
    this.attachment = this.webview.attach(view.webview);
    view.onDidDispose(() => {
      this.attachment?.dispose();
      this.attachment = undefined;
    });
  }
}
