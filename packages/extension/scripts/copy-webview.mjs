#!/usr/bin/env node
// Copies the built Vite bundle into the packaged extension media path.
//
//   pnpm -C packages/webview build
//   pnpm -C packages/extension package:webview

import { cpSync, existsSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const extension = join(dirname(fileURLToPath(import.meta.url)), "..");
const source = join(extension, "..", "webview", "dist");
const target = join(extension, "media", "webview");

if (!existsSync(join(source, "index.html"))) {
  throw new Error("build the webview first: pnpm -C packages/webview build");
}

rmSync(target, { recursive: true, force: true });
cpSync(source, target, { recursive: true });
console.log(`Copied ${source} -> ${target}`);
