#!/usr/bin/env node
// Measures the renderer's frame cost over a pan of the built harness. Not a CI gate.
//
//   pnpm -C packages/webview build
//   node scripts/bench.ts [frames]
//
// Headless Chromium throttles requestAnimationFrame to ~12 Hz, so the bench times
// the pan + render call itself instead of waiting for the compositor.

import { existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const dist = join(root, "packages", "webview", "dist");
const frames = Number(process.argv[2] ?? 120);

if (!existsSync(join(dist, "index.html"))) {
  throw new Error("build the webview first: pnpm -C packages/webview build");
}

const browser = await chromium.launch({ args: ["--allow-file-access-from-files"] });
try {
  const page = await browser.newPage({ viewport: { width: 1280, height: 800 } });
  await page.goto(`${pathToFileURL(join(dist, "index.html")).href}?theme=dark`);
  await page.waitForFunction(() => window.__TESSERA_READY__ === true, null, {
    timeout: 15_000,
  });

  const stats = await page.evaluate(() => window.__TESSERA_STATS__);
  if (!stats || stats.nodes === 0 || stats.edges === 0) {
    throw new Error("the scene did not report any blocks or wires");
  }

  const result = await page.evaluate((count) => {
    const step = window.__TESSERA_PAN_STEP__;
    if (!step) {
      return { median: Number.NaN, p95: Number.NaN };
    }
    const samples: number[] = [];
    for (let index = 0; index < count; index += 1) {
      const start = performance.now();
      step(2, 0);
      samples.push(performance.now() - start);
    }
    samples.sort((left, right) => left - right);
    const at = (quantile: number): number =>
      samples[Math.min(samples.length - 1, Math.floor(samples.length * quantile))];
    return { median: at(0.5), p95: at(0.95) };
  }, frames);

  console.log(
    `frame time: median ${result.median.toFixed(2)} ms, p95 ${result.p95.toFixed(2)} ms over ${frames} frames (${stats.nodes} blocks, ${stats.edges} wires)`,
  );
} finally {
  await browser.close();
}
