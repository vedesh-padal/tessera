import * as vscode from "vscode";

import type { StubView } from "./stub-views.js";

/** One item, so a contributed view never reports that it has no provider. */
export class StubTreeProvider implements vscode.TreeDataProvider<vscode.TreeItem> {
  private readonly item: vscode.TreeItem;

  constructor(view: StubView) {
    this.item = new vscode.TreeItem(view.message, vscode.TreeItemCollapsibleState.None);
    this.item.tooltip = `${view.id} is reserved for a later task`;
  }

  getChildren(): vscode.TreeItem[] {
    return [this.item];
  }

  getTreeItem(item: vscode.TreeItem): vscode.TreeItem {
    return item;
  }
}
