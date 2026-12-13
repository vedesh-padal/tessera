#!/usr/bin/env node
// Regenerates fixtures/scene-module.json from the engine, so the webview harness
// never reads a hand-written scene.
//
//   cargo build -p tess-daemon
//   node scripts/gen-scene-fixture.mjs [--check]

import { spawn } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const binary = join(
  root,
  "target",
  "debug",
  process.platform === "win32" ? "tessera-engine.exe" : "tessera-engine",
);
// The daemon seeds the layout with this value, so keep it checkout-independent:
// an absolute path would make the committed coordinates differ on CI.
const fixture = "fixtures/rust-small";
const target = join(root, "fixtures", "scene-module.json");
const check = process.argv.includes("--check");

const child = spawn(binary, [], {
  cwd: root,
  env: { ...process.env, TESSERA_FIXTURE: fixture },
  stdio: ["pipe", "pipe", "inherit"],
});

let buffer = Buffer.alloc(0);
const pending = new Map();
let nextId = 1;

child.stdout.on("data", (chunk) => {
  buffer = Buffer.concat([buffer, chunk]);
  for (;;) {
    const headerEnd = buffer.indexOf("\r\n\r\n");
    if (headerEnd < 0) return;
    const match = /content-length:\s*(\d+)/i.exec(buffer.subarray(0, headerEnd).toString("ascii"));
    if (!match) return;
    const length = Number(match[1]);
    if (buffer.length < headerEnd + 4 + length) return;
    const body = JSON.parse(buffer.subarray(headerEnd + 4, headerEnd + 4 + length).toString("utf8"));
    buffer = buffer.subarray(headerEnd + 4 + length);
    const waiter = pending.get(body.id);
    if (waiter) {
      pending.delete(body.id);
      waiter(body);
    }
  }
});

function frame(message) {
  const body = Buffer.from(JSON.stringify(message), "utf8");
  return Buffer.concat([Buffer.from(`Content-Length: ${body.length}\r\n\r\n`, "ascii"), body]);
}

function notify(method) {
  child.stdin.write(frame({ jsonrpc: "2.0", method }));
}

function send(method, params) {
  const id = nextId++;
  child.stdin.write(frame({ jsonrpc: "2.0", id, method, params }));
  return new Promise((resolvePromise) => pending.set(id, resolvePromise));
}

const initialized = await send("initialize", {
  protocolVersion: 1,
  clientInfo: { name: "scene-fixture", version: "0.0.0" },
  workspaceFolders: [],
  capabilities: { webview: false, lm: false, git: false },
  settings: {},
});
if (!initialized.result) throw new Error(`initialize failed: ${JSON.stringify(initialized)}`);

const scene = await send("layout/scene", {
  canvasId: "canvas_root",
  camera: { x: 0, y: 0, zoom: 1, viewport: { width: 10000, height: 10000 }, dpr: 1 },
  level: "module",
  filters: {
    kinds: null,
    edgeKinds: [],
    visibility: "all",
    languages: [],
    tests: true,
    external: true,
    diff: "all",
    heatmap: "none",
  },
  margin: 200,
});
if (!scene.result) throw new Error(`layout/scene failed: ${JSON.stringify(scene)}`);

await send("shutdown", {});
notify("exit");
child.stdin.end();
if (child.exitCode === null) {
  child.kill();
}

const rendered = `${JSON.stringify(scene.result, null, 2)}\n`;
const counts = `${scene.result.nodes.length} nodes, ${scene.result.edges.length} edges`;

if (check) {
  const current = readFileSync(target, "utf8");
  if (current !== rendered) {
    console.error(
      `fixtures/scene-module.json is stale; run node scripts/gen-scene-fixture.mjs (engine: ${counts})`,
    );
    process.exitCode = 1;
  } else {
    console.log(`fixtures/scene-module.json is current (${counts})`);
  }
} else {
  writeFileSync(target, rendered);
  console.log(`Wrote ${target} (${counts})`);
}
