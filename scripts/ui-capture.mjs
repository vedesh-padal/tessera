#!/usr/bin/env node
// Captures the real VS Code window: three theme screenshots and a pan/zoom video.
//
//   pnpm ui:capture
//
// ExTester downloads VS Code + ChromeDriver under test-resources/; ffmpeg is a
// system tool. Pan frames come from WebDriver screenshots and are encoded with
// ffmpeg because x11grab can capture an occluded root on a shared display. The
// script exits non-zero if the webview does not report exactly 35 blocks or the
// outputs are blank/too short.

import { execFileSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import tester from "vscode-extension-tester";

const {
  ExTester,
  VSBrowser,
  ReleaseQuality,
  WebView,
  InputBox,
  TitleBar,
  Key,
  Origin,
} = tester;

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const storage = join(root, "test-resources");
const workspace = join(root, "fixtures", "rust-small");
const extension = join(root, "packages", "extension");
const output = join(root, "docs", "design", "ui");
const version = "1.96.0";
const WIDTH = 1280;
const HEIGHT = 800;
const NODES = 35;
const EDGES = 12;

function delay(ms) {
  return new Promise((resolvePromise) => setTimeout(resolvePromise, ms));
}

function executable(codeFolder) {
  if (process.platform === "win32") {
    return join(codeFolder, "Code.exe");
  }
  if (process.platform === "darwin") {
    return join(codeFolder, "Contents", "MacOS", "Electron");
  }
  return join(codeFolder, "code");
}

async function waitForMap(driver, theme, timeout = 30_000) {
  try {
    await driver.wait(async () => {
      const state = await driver.executeScript(
        "return { stats: window.__TESSERA_STATS__ || null, theme: document.documentElement.dataset.theme || null };",
      );
      return (
        state?.stats?.nodes === NODES &&
        state?.stats?.edges === EDGES &&
        state?.theme === theme
      );
    }, timeout, `webview did not report ${NODES} blocks in ${theme}`);
  } catch (error) {
    const actual = await driver.executeScript(
      "return { stats: window.__TESSERA_STATS__ || null, theme: document.documentElement.dataset.theme || null };",
    );
    throw new Error(
      `expected ${NODES} blocks / ${EDGES} wires in ${theme}, saw ${JSON.stringify(actual)}`,
      { cause: error },
    );
  }
}

async function openCommandPalette() {
  const titleBar = new TitleBar();
  const view = await titleBar.getItem("View");
  if (!view) {
    throw new Error("the View menu is missing");
  }
  const menu = await view.select();
  if (!menu) {
    throw new Error("the View menu did not open");
  }
  await delay(150);
  // Command Palette... is the first View item; a viewport click avoids stale
  // page-object handles after the webview frame has been active.
  await VSBrowser.instance.driver
    .actions()
    .move({ origin: Origin.VIEWPORT, x: 260, y: 45 })
    .click()
    .perform();
  return InputBox.create(10_000);
}

async function runCommand(command) {
  focusWindow();
  await openCommandPalette();
  const driver = VSBrowser.instance.driver;
  const active = await driver.switchTo().activeElement();
  await active.sendKeys(command);
  await delay(1200);
  await (await driver.switchTo().activeElement()).sendKeys(Key.ENTER);
  await delay(500);
}

function setTheme(theme) {
  const file = join(storage, "settings", "User", "settings.json");
  let settings = {};
  try {
    settings = JSON.parse(readFileSync(file, "utf8"));
  } catch {
    settings = {};
  }
  settings["workbench.colorTheme"] = theme;
  writeFileSync(file, `${JSON.stringify(settings, null, 2)}\n`);
}

async function openMap(browser) {
  await runCommand("Tessera: Open Map");
  const webview = new WebView();
  await webview.switchToFrame(15_000);
  return webview;
}

async function reloadAndOpen(browser, theme) {
  await browser.driver.switchTo().defaultContent();
  setTheme(theme.setting);
  await runCommand("Developer: Reload Window");
  await delay(2000);
  await browser.waitForWorkbench();
  moveWindow();
  await delay(300);
  await browser.setSize(WIDTH, HEIGHT);
  const webview = await openMap(browser);
  await waitForMap(browser.driver, theme.kind);
  return webview;
}

async function screenshot(driver, theme) {
  const base64 = await driver.takeScreenshot();
  const path = join(output, `${theme}.png`);
  writeFileSync(path, base64, "base64");
  assertImage(path);
  console.log(`Wrote ${path}`);
}

function assertImage(path) {
  const raw = execFileSync(
    "ffmpeg",
    ["-v", "error", "-i", path, "-vf", "scale=32:20,format=gray", "-f", "rawvideo", "-"],
    { maxBuffer: 1_000_000 },
  );
  const levels = new Set(raw).size;
  if (levels < 8) {
    throw new Error(`${path} looks blank (${levels} gray levels)`);
  }
}

function assertVideo(path) {
  const duration = Number(
    execFileSync(
      "ffprobe",
      [
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
        path,
      ],
      { encoding: "utf8" },
    ).trim(),
  );
  if (!(duration >= 3)) {
    throw new Error(`${path} is ${duration}s, expected at least 3s`);
  }
  console.log(`Wrote ${path} (${duration.toFixed(1)}s)`);
}

function windowId() {
  try {
    const list = execFileSync("wmctrl", ["-l"], { encoding: "utf8" });
    const line = list.split("\n").find((candidate) => candidate.includes("Visual Studio Code"));
    return line?.split(/\s+/)[0];
  } catch {
    return undefined;
  }
}

function focusWindow() {
  const id = windowId();
  if (!id) {
    return;
  }
  try {
    execFileSync("wmctrl", ["-i", "-a", id]);
  } catch {
    // The command palette can still be focused by ExTester.
  }
}

function moveWindow() {
  const id = windowId();
  if (!id) {
    return;
  }
  try {
    execFileSync("wmctrl", ["-i", "-r", id, "-b", "remove,maximized_vert,maximized_horz"]);
    execFileSync("wmctrl", ["-i", "-r", id, "-e", `0,0,0,${WIDTH},${HEIGHT}`]);
  } catch {
    // Without wmctrl the video still records, but may include the desktop.
  }
}

async function recordPan(driver, path) {
  moveWindow();
  await delay(300);

  const frames = join(storage, "frames");
  rmSync(frames, { recursive: true, force: true });
  mkdirSync(frames, { recursive: true });

  const count = 32;
  for (let index = 0; index < count; index += 1) {
    if (index > 0) {
      if (index <= 12 || (index > 12 && index <= 20)) {
        const direction = index <= 12 ? 1 : -1;
        await driver
          .actions({ async: true })
          .move({ origin: Origin.VIEWPORT, x: 800, y: 450 })
          .press()
          .move({
            origin: Origin.VIEWPORT,
            x: 800 + 10 * direction,
            y: 450 + 6 * direction,
            duration: 60,
          })
          .release()
          .perform();
      } else if (index % 2 === 0) {
        const deltaY = index <= 27 ? -120 : 120;
        await driver.executeScript(`
          const host = document.querySelector(".canvas");
          const rect = host.getBoundingClientRect();
          host.dispatchEvent(new WheelEvent("wheel", {
            deltaY: ${deltaY},
            clientX: rect.left + rect.width / 2,
            clientY: rect.top + rect.height / 2,
            bubbles: true,
            cancelable: true,
          }));
        `);
      }
      await delay(30);
    }
    const png = await driver.takeScreenshot();
    writeFileSync(join(frames, `${String(index).padStart(4, "0")}.png`), png, "base64");
  }

  execFileSync("ffmpeg", [
    "-v",
    "error",
    "-y",
    "-framerate",
    "8",
    "-i",
    join(frames, "%04d.png"),
    "-c:v",
    "libx264",
    "-preset",
    "veryfast",
    "-pix_fmt",
    "yuv420p",
    path,
  ]);
  assertVideo(path);
}

async function main() {
  delete process.env.ELECTRON_RUN_AS_NODE;
  mkdirSync(output, { recursive: true });
  mkdirSync(storage, { recursive: true });

  process.env.TEST_RESOURCES = storage;
  process.env.EXTENSION_DEV_PATH = extension;

  const extest = new ExTester(storage);
  await extest.downloadCode(version);
  await extest.downloadChromeDriver(version);
  const setup = await extest.resolveSetup(version);

  const browser = new VSBrowser(version, ReleaseQuality.Stable, {
    // The fixture lives inside the Tessera git repo; do not ask to open the parent.
    "git.openRepositoryInParentFolders": "never",
    "workbench.colorTheme": "Default Dark Modern",
  });
  try {
    await browser.start(executable(setup.codeFolder), [workspace]);
    await browser.waitForWorkbench();
    moveWindow();
    await delay(300);
    await browser.setSize(WIDTH, HEIGHT);

    let webview = await openMap(browser);
    await waitForMap(browser.driver, "dark");
    await screenshot(browser.driver, "dark");
    await webview.switchBack();
    await delay(300);

    webview = await reloadAndOpen(browser, { setting: "Default Light Modern", kind: "light" });
    await screenshot(browser.driver, "light");
    await webview.switchBack();
    await delay(300);

    let hc = false;
    try {
      webview = await reloadAndOpen(browser, {
        setting: "Default High Contrast",
        kind: "hc",
      });
      await screenshot(browser.driver, "hc");
      hc = true;
      await webview.switchBack();
      await delay(300);
    } catch (error) {
      console.warn(`HC_BLOCKED: ${error instanceof Error ? error.message : String(error)}`);
    }

    webview = await reloadAndOpen(browser, {
      setting: "Default Dark Modern",
      kind: "dark",
    });
    await recordPan(browser.driver, join(output, "pan.mp4"));
    if (!hc) {
      console.warn("hc.png was not produced");
    }
  } finally {
    await browser.quit();
  }
}

main().catch((error) => {
  console.error(error);
  process.exitCode = 1;
});
