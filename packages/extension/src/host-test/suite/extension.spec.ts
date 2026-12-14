import * as assert from "node:assert/strict";

import * as vscode from "vscode";

suite("Tessera extension host", function () {
  this.timeout(30_000);

  test("registers Tessera: Open Map and opens one Tessera Map tab", async () => {
    const extension = vscode.extensions.getExtension("vedesh-padal.tessera");
    assert.ok(extension, "the Tessera extension is loaded");
    await extension.activate();

    // Deliberately no fallback: removing the command registration must fail here.
    const commands = await vscode.commands.getCommands(true);
    assert.ok(commands.includes("tessera.openMap"), "tessera.openMap is registered");

    await vscode.commands.executeCommand("tessera.openMap");
    await vscode.commands.executeCommand("tessera.openMap");

    const tab = await waitForTab("Tessera Map", 10_000);
    assert.ok(tab, "a Tessera Map tab exists");
    assert.ok(tab.input instanceof vscode.TabInputWebview, "the tab is a webview");
    assert.ok(tab.input.viewType.includes("tessera.map"), "the tab is the Tessera map");

    const tabs = vscode.window.tabGroups.all
      .flatMap((group) => group.tabs)
      .filter((candidate) => candidate.label === "Tessera Map");
    assert.equal(tabs.length, 1, "the command reveals the singleton panel");

    await vscode.window.tabGroups.close(tab);
  });
});

async function waitForTab(label: string, timeoutMs: number): Promise<vscode.Tab | undefined> {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    const tab = vscode.window.tabGroups.all
      .flatMap((group) => group.tabs)
      .find((candidate) => candidate.label === label);
    if (tab) {
      return tab;
    }
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return undefined;
}
