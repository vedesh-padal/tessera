import * as path from "node:path";

import { glob } from "glob";
import Mocha = require("mocha");

/** Mocha entry point loaded by `@vscode/test-electron` inside the host. */
export async function run(): Promise<void> {
  const mocha = new Mocha({
    ui: "tdd",
    color: true,
    timeout: 30_000,
  });
  const testsRoot = __dirname;
  const files = await glob("**/*.spec.js", { cwd: testsRoot });
  if (files.length === 0) {
    throw new Error(`no host tests under ${testsRoot}`);
  }
  for (const file of files) {
    mocha.addFile(path.resolve(testsRoot, file));
  }

  await new Promise<void>((resolve, reject) => {
    mocha.run((failures) => {
      if (failures > 0) {
        reject(new Error(`${failures} host test(s) failed`));
      } else {
        resolve();
      }
    });
  });
}
