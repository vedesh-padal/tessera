import * as path from "node:path";

import { runTests } from "@vscode/test-electron";
import { globSync } from "glob";

/**
 * Launches a real VS Code on the Rust fixture (`06 §22.3`).
 *
 * The host suite only checks the extension surface: command registration and
 * the editor tab. The webview DOM and CSP remain unit/harness concerns.
 */
async function main(): Promise<void> {
  // Agent shells can inherit Electron's Node mode; VS Code must launch as the app.
  delete process.env.ELECTRON_RUN_AS_NODE;

  const extensionDevelopmentPath = path.resolve(__dirname, "../..");
  const extensionTestsPath = path.resolve(__dirname, "suite/index.js");
  const workspace = path.resolve(__dirname, "../../../../fixtures/rust-small");
  const cachePath = path.resolve(__dirname, "../../../../.vscode-test");

  const rustFiles = globSync("**/*.rs", { cwd: workspace });
  if (rustFiles.length === 0) {
    throw new Error(`no Rust sources under ${workspace}; run from a clean checkout`);
  }

  const code = await runTests({
    version: "1.96.0",
    cachePath,
    extensionDevelopmentPath,
    extensionTestsPath,
    launchArgs: [
      workspace,
      "--disable-workspace-trust",
      "--skip-welcome",
      "--skip-release-notes",
      "--disable-gpu",
    ],
  });

  if (code !== 0) {
    throw new Error(`VS Code extension host exited with ${code}`);
  }
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
