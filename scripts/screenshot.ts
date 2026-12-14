#!/usr/bin/env node
// Renders the built harness at 1280×800 in three themes plus a 480×800 narrow
// dark shot, then writes docs/design/screenshots.
//
//   pnpm -C packages/webview build
//   node scripts/screenshot.ts
//
// Fails when a theme is missing a --vscode-* variable, the canvas is blank, or
// the narrow header still shows the stats/hint.

import { existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { chromium } from "playwright";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const dist = join(root, "packages", "webview", "dist");
const outDir = join(root, "docs", "design", "screenshots");

const SHOTS = [
  { theme: "light", width: 1280, height: 800, file: "module-light.png" },
  { theme: "dark", width: 1280, height: 800, file: "module-dark.png" },
  { theme: "hc", width: 1280, height: 800, file: "module-hc.png" },
  { theme: "dark", width: 480, height: 800, file: "module-dark-narrow.png", narrow: true },
] as const;
const VSCODE_VARS = [
  "--vscode-editor-background",
  "--vscode-sideBar-background",
  "--vscode-editorWidget-background",
  "--vscode-panel-border",
  "--vscode-focusBorder",
  "--vscode-foreground",
  "--vscode-descriptionForeground",
  "--vscode-disabledForeground",
  "--vscode-button-foreground",
  "--vscode-button-background",
  "--vscode-editor-selectionBackground",
  "--vscode-list-hoverBackground",
  "--vscode-list-activeSelectionBackground",
  "--vscode-testing-iconPassed",
  "--vscode-editorWarning-foreground",
  "--vscode-errorForeground",
  "--vscode-editorInfo-foreground",
  "--vscode-font-family",
  "--vscode-editor-font-family",
];

if (!existsSync(join(dist, "index.html"))) {
  throw new Error("build the webview first: pnpm -C packages/webview build");
}
mkdirSync(outDir, { recursive: true });

const browser = await chromium.launch({ args: ["--allow-file-access-from-files"] });
try {
  for (const shot of SHOTS) {
    const page = await browser.newPage({
      viewport: { width: shot.width, height: shot.height },
    });
    await page.goto(`${pathToFileURL(join(dist, "index.html")).href}?theme=${shot.theme}`);
    await page.waitForFunction(() => window.__TESSERA_READY__ === true, null, {
      timeout: 15_000,
    });

    const missing = await page.evaluate(
      (names) =>
        names.filter(
          (name) => getComputedStyle(document.documentElement).getPropertyValue(name).trim() === "",
        ),
      VSCODE_VARS,
    );
    if (missing.length > 0) {
      throw new Error(`${shot.file}: undefined variables ${missing.join(", ")}`);
    }

    if (shot.narrow === true) {
      const hidden = await page.evaluate(() => {
        const meta = document.querySelector(".topbar__meta");
        const hint = document.querySelector(".topbar__hint");
        return (
          meta !== null &&
          hint !== null &&
          getComputedStyle(meta).display === "none" &&
          getComputedStyle(hint).display === "none"
        );
      });
      if (!hidden) {
        throw new Error(`${shot.file}: the narrow header still shows stats or the hint`);
      }
    }

    const result = await page.evaluate(() => {
      const rootTheme = document.documentElement.dataset.theme;
      const stats = window.__TESSERA_STATS__;
      const view = window.__TESSERA_VIEW__;
      const canvas = document.querySelector("canvas");
      if (!canvas || !stats || !view) {
        return { rootTheme, stats, view, colors: 0, changed: 0, total: 0 };
      }

      const probe = document.createElement("canvas");
      probe.width = 160;
      probe.height = 100;
      const context = probe.getContext("2d");
      if (!context) {
        return { rootTheme, stats, view, colors: 0, changed: 0, total: 0 };
      }
      context.drawImage(canvas, 0, 0, probe.width, probe.height);
      const data = context.getImageData(0, 0, probe.width, probe.height).data;
      const counts = new Map<string, number>();
      for (let index = 0; index < data.length; index += 4) {
        const key = `${data[index]},${data[index + 1]},${data[index + 2]}`;
        counts.set(key, (counts.get(key) ?? 0) + 1);
      }
      const background = [...counts.entries()].sort((left, right) => right[1] - left[1])[0]?.[0];
      const total = probe.width * probe.height;
      const changed = total - (counts.get(background ?? "") ?? 0);
      return {
        rootTheme,
        stats,
        view,
        colors: counts.size,
        changed,
        total,
      };
    });

    if (result.rootTheme !== shot.theme) {
      throw new Error(`${shot.file}: data-theme is ${String(result.rootTheme)}`);
    }
    if (!result.stats || result.stats.nodes !== 35 || result.stats.edges !== 12) {
      throw new Error(`${shot.file}: the scene did not report 35 nodes / 12 wires`);
    }
    if (result.colors < 20) {
      throw new Error(`${shot.file}: the canvas looks blank (${result.colors} sampled colors)`);
    }
    if (result.changed / result.total < 0.05) {
      throw new Error(
        `${shot.file}: the canvas looks blank (${result.changed}/${result.total} non-background pixels)`,
      );
    }

    const path = join(outDir, shot.file);
    await page.screenshot({ path });
    console.log(
      `Wrote ${path} (${result.colors} colors, ${Math.round((result.changed / result.total) * 100)}% covered)`,
    );
    await page.close();
  }
} finally {
  await browser.close();
}
