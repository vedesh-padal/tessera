import assert from "node:assert/strict";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { dirname, join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const packageDir = join(dirname(fileURLToPath(import.meta.url)), "..");
const root = join(packageDir, "..", "..");
const dist = join(packageDir, "dist");

const tokens = readFileSync(join(root, "packages", "design", "tokens.css"), "utf8");
const harness = readFileSync(join(packageDir, "src", "harness.css"), "utf8");
const html = readFileSync(join(dist, "index.html"), "utf8");

/** Every `--vscode-*` variable the token sheet reads. */
const required = [...new Set([...tokens.matchAll(/var\((--vscode-[A-Za-z-]+)/g)].map((m) => m[1]))];

function themeBlock(theme) {
  const match = new RegExp(`\\[data-theme="${theme}"\\]\\s*\\{([\\s\\S]*?)\\}`).exec(harness);
  assert.ok(match, `missing [data-theme="${theme}"] block`);
  return match[1];
}

test("the harness defines every --vscode-* variable the webview reads", () => {
  assert.ok(required.length >= 15, "the token sheet should read the VS Code palette");

  for (const theme of ["dark", "light", "hc"]) {
    const block = themeBlock(theme);
    for (const name of required) {
      assert.match(
        block,
        new RegExp(`${name}\\s*:`),
        `[data-theme="${theme}"] does not define ${name}`,
      );
    }
  }
});

test("the built bundle has no absolute asset paths", () => {
  const references = [...html.matchAll(/(?:src|href)="([^"]+)"/g)].map((match) => match[1]);
  assert.ok(references.length > 0, "the bundle should reference its assets");
  for (const reference of references) {
    assert.ok(
      !reference.startsWith("/"),
      `absolute asset path ${reference} breaks file:// and webview URIs`,
    );
  }

  const assets = join(dist, "assets");
  for (const name of readdirSync(assets)) {
    const text = readFileSync(join(assets, name), "utf8");
    assert.ok(!text.includes('"/assets/'), `${name} contains an absolute asset path`);
  }
});

test("the committed scene fixture is the engine's Module scene", () => {
  const scene = JSON.parse(readFileSync(join(root, "fixtures", "scene-module.json"), "utf8"));
  assert.equal(scene.apiVersion, 1);
  assert.equal(scene.level, "module");
  assert.equal(scene.nodes.length, 38);
  assert.equal(scene.edges.length, 12);
  assert.ok(scene.extent.w > 0 && scene.extent.h > 0);
  assert.ok(
    !scene.nodes.some((node) => node.kind === "file" && node.name === "other.rs"),
    "the childless file card should be hidden",
  );
});

test("the three wide screenshots are 1280×800 and not empty", () => {
  for (const theme of ["light", "dark", "hc"]) {
    assertScreenshot(`module-${theme}.png`, 1280, 800);
  }
});

test("the narrow dark screenshot is 480×800", () => {
  assertScreenshot("module-dark-narrow.png", 480, 800);
});

function assertScreenshot(file, width, height) {
  const path = join(root, "docs", "design", "screenshots", file);
  assert.ok(existsSync(path), `missing ${path}; run node scripts/screenshot.ts`);
  assert.ok(statSync(path).size > 10_000, `${path} is suspiciously small`);

  const png = readFileSync(path);
  assert.equal(png.toString("ascii", 12, 16), "IHDR", `${path} is not a PNG`);
  assert.equal(png.readUInt32BE(16), width, `${path} is not ${width} px wide`);
  assert.equal(png.readUInt32BE(20), height, `${path} is not ${height} px tall`);
}
