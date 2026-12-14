#!/usr/bin/env node
// Captures the real engine scene for a folder in the built standalone harness
// (`04 §6.2`, `04 §12`, `07 §13`).
//
//   cargo build --workspace
//   pnpm -C packages/webview build
//   node scripts/scene-capture.mjs [folder] [--folder <path>]
//        [--zooms 0.12,0.40,1.00,1.60] [--focus tess-layout]
//
// Writes repo-fit.png, repo-closeup.png, repo-z<zoom>.png under
// docs/design/screenshots and docs/design/ui/repo-zoom.{mp4,webm}.

import { execFileSync, spawn, spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
} from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { dirname, extname, join, resolve, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

import { chromium } from "playwright";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const binary = join(
  root,
  "target",
  "debug",
  process.platform === "win32" ? "tessera-engine.exe" : "tessera-engine",
);
const dist = join(root, "packages", "webview", "dist");
const screenshotsDir = join(root, "docs", "design", "screenshots");
const uiDir = join(root, "docs", "design", "ui");
const DEFAULT_ZOOMS = "0.12,0.40,1.00,1.60";
const WIDTH = 1280;
const HEIGHT = 800;

function parseArgs(argv) {
  let folder = null;
  let zoomSpec = DEFAULT_ZOOMS;
  let focus = "tess-layout";
  let checkLevels = false;
  for (let index = 0; index < argv.length; index += 1) {
    const argument = argv[index];
    if (argument === "--check-levels") {
      checkLevels = true;
    } else if (argument === "--folder") {
      folder = argv[++index] ?? null;
    } else if (argument.startsWith("--folder=")) {
      folder = argument.slice("--folder=".length);
    } else if (argument === "--zooms") {
      zoomSpec = argv[++index] ?? "";
    } else if (argument.startsWith("--zooms=")) {
      zoomSpec = argument.slice("--zooms=".length);
    } else if (argument === "--focus") {
      focus = argv[++index] ?? "";
    } else if (argument.startsWith("--focus=")) {
      focus = argument.slice("--focus=".length);
    } else if (argument.startsWith("-")) {
      throw new Error(`unknown option: ${argument}`);
    } else if (folder === null) {
      folder = argument;
    } else {
      throw new Error(`unexpected argument: ${argument}`);
    }
  }
  if (!focus) {
    throw new Error("--focus needs a node name");
  }
  const zoomTokens = zoomSpec
    .split(",")
    .map((token) => token.trim())
    .filter(Boolean);
  if (zoomTokens.length === 0) {
    throw new Error("--zooms needs at least one zoom");
  }
  const zooms = [];
  for (const token of zoomTokens) {
    if (/^fit$/i.test(token)) {
      zooms.push({ token: "fit", kind: "fit" });
      continue;
    }
    if (!/^(?:\d+(?:\.\d+)?|\.\d+)$/.test(token)) {
      throw new Error(`invalid zoom: ${token}`);
    }
    const value = Number(token);
    if (!Number.isFinite(value) || value <= 0) {
      throw new Error(`invalid zoom: ${token}`);
    }
    zooms.push({ token, kind: "zoom", zoom: value });
  }
  return {
    folder: resolve(process.cwd(), folder ?? root),
    zooms,
    focus,
    checkLevels,
  };
}

function frame(message) {
  const body = Buffer.from(JSON.stringify(message), "utf8");
  return Buffer.concat([Buffer.from(`Content-Length: ${body.length}\r\n\r\n`, "ascii"), body]);
}

async function fetchScenesFromEngine(folder, focusName) {
  if (!existsSync(binary)) {
    throw new Error(`engine binary not found at ${binary}; run cargo build --workspace`);
  }
  const child = spawn(binary, [], {
    cwd: root,
    stdio: ["pipe", "pipe", "pipe"],
  });
  let buffer = Buffer.alloc(0);
  let stderr = "";
  let nextId = 1;
  let finished = false;
  const pending = new Map();
  const notifications = [];
  const waiters = new Map();

  child.stderr.setEncoding("utf8");
  child.stderr.on("data", (chunk) => {
    stderr += chunk;
  });

  function failAll(error) {
    for (const waiter of pending.values()) {
      waiter.reject(error);
    }
    pending.clear();
    for (const waiter of waiters.values()) {
      waiter.reject(error);
    }
    waiters.clear();
  }

  child.on("error", (error) => failAll(error));
  child.on("exit", (code) => {
    if (!finished) {
      failAll(
        new Error(
          `engine exited with code ${code ?? "null"}${stderr.trim() ? `: ${stderr.trim()}` : ""}`,
        ),
      );
    }
  });
  child.stdout.on("data", (chunk) => {
    buffer = Buffer.concat([buffer, chunk]);
    for (;;) {
      const headerEnd = buffer.indexOf("\r\n\r\n");
      if (headerEnd < 0) {
        return;
      }
      const match = /content-length:\s*(\d+)/i.exec(
        buffer.subarray(0, headerEnd).toString("ascii"),
      );
      if (!match) {
        failAll(new Error("engine reply has no Content-Length"));
        return;
      }
      const length = Number(match[1]);
      if (buffer.length < headerEnd + 4 + length) {
        return;
      }
      const body = JSON.parse(
        buffer.subarray(headerEnd + 4, headerEnd + 4 + length).toString("utf8"),
      );
      buffer = buffer.subarray(headerEnd + 4 + length);
      if (body.id === undefined) {
        if (typeof body.method !== "string") {
          continue;
        }
        if (body.method === "index/error") {
          const error = new Error(
            `index/error: ${body.params?.message ?? JSON.stringify(body.params)}`,
          );
          for (const [method, waiter] of waiters) {
            if (method === "index/ready") {
              waiters.delete(method);
              waiter.reject(error);
            }
          }
          continue;
        }
        const waiter = waiters.get(body.method);
        if (waiter) {
          waiters.delete(body.method);
          waiter.resolve(body.params);
        } else {
          notifications.push({ method: body.method, params: body.params });
        }
        continue;
      }
      const waiter = pending.get(body.id);
      if (waiter) {
        pending.delete(body.id);
        if (body.error) {
          waiter.reject(new Error(`${body.error.code}: ${body.error.message}`));
        } else {
          waiter.resolve(body.result);
        }
      }
    }
  });

  function send(method, params) {
    if (child.exitCode !== null) {
      return Promise.reject(
        new Error(`engine already exited${stderr.trim() ? `: ${stderr.trim()}` : ""}`),
      );
    }
    const id = nextId++;
    const message = { jsonrpc: "2.0", id, method };
    if (params !== undefined) {
      message.params = params;
    }
    child.stdin.write(frame(message));
    return new Promise((resolvePromise, reject) => {
      const timer = setTimeout(() => {
        pending.delete(id);
        reject(new Error(`${method} timed out`));
      }, 60_000);
      timer.unref();
      pending.set(id, {
        resolve: (value) => {
          clearTimeout(timer);
          resolvePromise(value);
        },
        reject: (error) => {
          clearTimeout(timer);
          reject(error);
        },
      });
    });
  }

  function notify(method) {
    child.stdin.write(frame({ jsonrpc: "2.0", method }));
  }

  function waitFor(method) {
    const index = notifications.findIndex((item) => item.method === method);
    if (index >= 0) {
      return Promise.resolve(notifications.splice(index, 1)[0].params);
    }
    return new Promise((resolvePromise, reject) => {
      const timer = setTimeout(() => {
        waiters.delete(method);
        reject(new Error(`timed out waiting for ${method}`));
      }, 60_000);
      timer.unref();
      waiters.set(method, {
        resolve: (value) => {
          clearTimeout(timer);
          resolvePromise(value);
        },
        reject: (error) => {
          clearTimeout(timer);
          reject(error);
        },
      });
    });
  }

  try {
    const initialized = await send("initialize", {
      protocolVersion: 1,
      clientInfo: { name: "scene-capture", version: "0.0.0" },
      workspaceFolders: [
        {
          name: folder.split(sep).pop() || "workspace",
          uri: pathToFileURL(folder).href,
        },
      ],
      capabilities: { webview: false, lm: false, git: false },
      settings: {},
    });
    if (!initialized || typeof initialized !== "object") {
      throw new Error(`initialize failed: ${JSON.stringify(initialized)}`);
    }
    notify("initialized");

    const started = await send("index/start", { mode: "auto" });
    if (!started?.jobId) {
      throw new Error(`index/start failed: ${JSON.stringify(started)}`);
    }
    const readyPromise = waitFor("index/ready");
    const ready = await readyPromise;

    const filters = {
      kinds: null,
      edgeKinds: [],
      visibility: "all",
      languages: [],
      tests: true,
      external: true,
      diff: "all",
      heatmap: "none",
    };
    const requestScene = async (level, camera) => {
      const params = { canvasId: "canvas_root", level, filters, margin: 200 };
      if (camera) {
        params.camera = camera;
      }
      const response = await send("layout/scene", params);
      if (!response || !Array.isArray(response.nodes) || !Array.isArray(response.edges)) {
        throw new Error(`layout/scene ${level} failed: ${JSON.stringify(response)}`);
      }
      if (response.nodes.length === 0) {
        throw new Error(`indexed ${level} scene for ${folder} has 0 nodes`);
      }
      return response;
    };
    const viewport = { width: WIDTH, height: HEIGHT - 40 };
    const cameraAt = (point, zoom) => ({ x: point.x, y: point.y, zoom, viewport, dpr: 1 });

    const moduleScene = await requestScene("module", undefined);
    const moduleFocus = focusFor(moduleScene, focusName);

    const architectureBase = await requestScene("architecture", undefined);
    const workspace = architectureBase.nodes.find((node) => node.kind === "workspace");
    const architectureCenter = workspace
      ? { x: workspace.x + workspace.w / 2, y: workspace.y + workspace.h / 2 }
      : {
          x: architectureBase.extent.x + architectureBase.extent.w / 2,
          y: architectureBase.extent.y + architectureBase.extent.h / 2,
        };
    const architectureCamera = cameraAt(architectureCenter, 0.12);
    const architectureScene = await requestScene("architecture", architectureCamera);

    const packageBase = await requestScene("package", undefined);
    const packageFocus = focusFor(packageBase, focusName);
    const packageCamera = cameraAt(packageFocus, 0.40);
    const packageScene = await requestScene("package", packageCamera);

    const moduleCamera = cameraAt(moduleFocus, 1.00);
    const moduleAnchorScene = await requestScene("module", moduleCamera);

    const codeBase = await requestScene("code", undefined);
    const codeFocus = codeFocusFor(codeBase, focusName);
    const codeCamera = cameraAt(codeFocus, 1.60);
    const codeScene = await requestScene("code", codeCamera);

    await send("shutdown");
    notify("exit");
    child.stdin.end();
    await new Promise((resolvePromise) => {
      const timer = setTimeout(() => {
        child.kill();
        resolvePromise();
      }, 1500);
      child.once("exit", () => {
        clearTimeout(timer);
        resolvePromise();
      });
    });
    finished = true;
    return {
      stats: ready?.stats ?? null,
      moduleScene,
      focus: moduleFocus,
      lod: {
        architecture: { scene: architectureScene, camera: architectureCamera },
        package: { scene: packageScene, camera: packageCamera },
        module: { scene: moduleAnchorScene, camera: moduleCamera },
        code: { scene: codeScene, camera: codeCamera },
      },
    };
  } catch (error) {
    if (stderr.trim()) {
      console.error(stderr.trim());
    }
    throw error;
  } finally {
    if (child.exitCode === null) {
      child.kill();
    }
  }
}

function startServer(scenes) {
  const sceneJson = new Map();
  for (const [key, value] of scenes) {
    sceneJson.set(key, JSON.stringify(value));
  }
  const mime = {
    ".html": "text/html; charset=utf-8",
    ".js": "text/javascript; charset=utf-8",
    ".css": "text/css; charset=utf-8",
    ".json": "application/json; charset=utf-8",
    ".svg": "image/svg+xml",
    ".png": "image/png",
    ".woff2": "font/woff2",
    ".wasm": "application/wasm",
  };
  const distRoot = resolve(dist);
  const server = createServer((request, response) => {
    try {
      const url = new URL(request.url ?? "/", "http://127.0.0.1");
      if (url.pathname === "/__tessera_scene__.json") {
        response.writeHead(200, {
          "content-type": "application/json; charset=utf-8",
          "cache-control": "no-store",
        });
        response.end(sceneJson.get("module"));
        return;
      }
      const sceneMatch = /^\/__tessera_scene__\/([a-z0-9_-]+)\.json$/.exec(url.pathname);
      if (sceneMatch) {
        const payload = sceneJson.get(sceneMatch[1]);
        if (!payload) {
          response.writeHead(404);
          response.end("scene not found");
          return;
        }
        response.writeHead(200, {
          "content-type": "application/json; charset=utf-8",
          "cache-control": "no-store",
        });
        response.end(payload);
        return;
      }
      let pathname = decodeURIComponent(url.pathname);
      if (pathname === "/") {
        pathname = "/index.html";
      }
      const file = resolve(distRoot, `.${pathname}`);
      if (file !== distRoot && !file.startsWith(`${distRoot}${sep}`)) {
        response.writeHead(403);
        response.end("forbidden");
        return;
      }
      if (!existsSync(file) || !statSync(file).isFile()) {
        response.writeHead(404);
        response.end("not found");
        return;
      }
      response.writeHead(200, {
        "content-type": mime[extname(file)] ?? "application/octet-stream",
        "cache-control": "no-store",
      });
      response.end(readFileSync(file));
    } catch (error) {
      response.writeHead(500);
      response.end(String(error));
    }
  });
  return new Promise((resolvePromise, reject) => {
    server.once("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      if (!address || typeof address === "string") {
        reject(new Error("could not read capture server port"));
        return;
      }
      resolvePromise({ server, base: `http://127.0.0.1:${address.port}` });
    });
  });
}

function focusFor(scene, focusName) {
  const crate = scene.nodes.find(
    (node) => node.kind === "crate" && node.name === focusName,
  );
  if (crate) {
    return {
      x: crate.x + crate.w / 2,
      y: crate.y + crate.h / 2,
      label: `crate ${focusName}`,
    };
  }
  const workspace = scene.nodes.find((node) => node.kind === "workspace");
  if (workspace) {
    return {
      x: workspace.x + workspace.w / 2,
      y: workspace.y + workspace.h / 2,
      label: `workspace ${workspace.name} (focus crate ${focusName} not found)`,
    };
  }
  return {
    x: scene.extent.x + scene.extent.w / 2,
    y: scene.extent.y + scene.extent.h / 2,
    label: `workspace centre (focus crate ${focusName} not found)`,
  };
}

function codeFocusFor(scene, focusName) {
  const byId = new Map(scene.nodes.map((node) => [node.id, node]));
  const crate = scene.nodes.find(
    (node) => node.kind === "crate" && node.name === focusName,
  );
  const inCrate = (node) => {
    if (!crate) {
      return true;
    }
    let current = node;
    while (current) {
      if (current.id === crate.id) {
        return true;
      }
      current = current.parentId ? byId.get(current.parentId) : undefined;
    }
    return false;
  };
  const candidates = scene.nodes.filter(
    (node) =>
      Array.isArray(node.codeLines) && node.codeLines.length > 0 && inCrate(node),
  );
  if (candidates.length === 0) {
    return focusFor(scene, focusName);
  }
  const leafCode = candidates.filter((node) =>
    ["function", "method", "constructor", "type_alias"].includes(node.kind),
  );
  const pool = leafCode.length > 0 ? leafCode : candidates;
  const center = crate
    ? { x: crate.x + crate.w / 2, y: crate.y + crate.h / 2 }
    : {
        x: scene.extent.x + scene.extent.w / 2,
        y: scene.extent.y + scene.extent.h / 2,
      };
  const maxLines = Math.max(...pool.map((node) => node.codeLines.length));
  const best = pool
    .filter((node) => node.codeLines.length === maxLines)
    .map((node) => ({
      node,
      distance: Math.hypot(node.x + node.w / 2 - center.x, node.y + node.h / 2 - center.y),
    }))
    .sort((left, right) => left.distance - right.distance || left.node.id.localeCompare(right.node.id))[0]
    .node;
  return {
    x: best.x + best.w / 2,
    y: best.y + best.h / 2,
    label: `code ${best.kind} ${best.name}`,
  };
}

function harnessUrl(base, camera, sceneKey = "module") {
  const scenePath =
    sceneKey === "module" ? "/__tessera_scene__.json" : `/__tessera_scene__/${sceneKey}.json`;
  const params = new URLSearchParams({
    theme: "dark",
    scene: scenePath,
  });
  if (camera) {
    params.set("camera", `${camera.x},${camera.y},${camera.zoom}`);
  }
  return `${base}/index.html?${params.toString()}`;
}

async function openReadyPage(browser, url, viewport = { width: WIDTH, height: HEIGHT }) {
  const page = await browser.newPage({ viewport, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.goto(url, { waitUntil: "load" });
  try {
    await page.waitForFunction(() => window.__TESSERA_READY__ === true, null, {
      timeout: 30_000,
    });
  } catch (error) {
    await page.close();
    throw new Error(
      `harness did not become ready: ${errors.join("; ") || error.message}`,
    );
  }
  return { page, errors };
}

async function sceneSample(page) {
  return page.evaluate(() => {
    const canvas = document.querySelector("canvas");
    if (!canvas) {
      return { colors: 0, changed: 0, total: 0, theme: null, stats: null, view: null };
    }
    const probe = document.createElement("canvas");
    probe.width = 160;
    probe.height = 100;
    const context = probe.getContext("2d");
    if (!context) {
      return {
        colors: 0,
        changed: 0,
        total: 0,
        theme: document.documentElement.dataset.theme,
        stats: window.__TESSERA_STATS__ ?? null,
        view: window.__TESSERA_VIEW__ ?? null,
      };
    }
    context.drawImage(canvas, 0, 0, probe.width, probe.height);
    const data = context.getImageData(0, 0, probe.width, probe.height).data;
    const counts = new Map();
    for (let index = 0; index < data.length; index += 4) {
      const key = `${data[index]},${data[index + 1]},${data[index + 2]}`;
      counts.set(key, (counts.get(key) ?? 0) + 1);
    }
    const background = [...counts.entries()].sort(
      (left, right) => right[1] - left[1],
    )[0]?.[0];
    const total = probe.width * probe.height;
    const changed = total - (counts.get(background ?? "") ?? 0);
    return {
      colors: counts.size,
      changed,
      total,
      theme: document.documentElement.dataset.theme,
      stats: window.__TESSERA_STATS__ ?? null,
      view: window.__TESSERA_VIEW__ ?? null,
    };
  });
}

function assertNotBlank(sample, label) {
  if (sample.colors < 20) {
    throw new Error(`${label}: canvas looks blank (${sample.colors} sampled colors)`);
  }
  if (sample.total === 0 || sample.changed / sample.total < 0.05) {
    throw new Error(
      `${label}: canvas looks blank (${sample.changed}/${sample.total} non-background pixels)`,
    );
  }
}

async function captureStill(
  browser,
  base,
  { file, label, camera, expectedNodes, sceneKey = "module" },
) {
  const { page, errors } = await openReadyPage(browser, harnessUrl(base, camera, sceneKey));
  try {
    const sample = await sceneSample(page);
    if (errors.length > 0) {
      throw new Error(`${label}: page error: ${errors.join("; ")}`);
    }
    if (sample.theme !== "dark") {
      throw new Error(`${label}: expected dark theme, saw ${String(sample.theme)}`);
    }
    if (!sample.stats || sample.stats.nodes !== expectedNodes) {
      throw new Error(
        `${label}: harness reported ${JSON.stringify(sample.stats)}, expected ${expectedNodes} nodes`,
      );
    }
    assertNotBlank(sample, label);
    await page.screenshot({ path: file });
    console.log(
      `Wrote ${file} (${sample.colors} colors, ${Math.round((sample.changed / sample.total) * 100)}% covered, zoom ${sample.view?.zoom?.toFixed(3) ?? "?"})`,
    );
  } finally {
    await page.close();
  }
}

function clamp(value, minimum, maximum) {
  return Math.min(maximum, Math.max(minimum, value));
}

function fitCamera(extent, viewport, padding = 40) {
  const width = Math.max(extent.w, 1);
  const height = Math.max(extent.h, 1);
  const zoom = clamp(
    Math.min((viewport.width - padding * 2) / width, (viewport.height - padding * 2) / height),
    0.05,
    3.0,
  );
  return {
    zoom,
    x: (viewport.width - extent.w * zoom) / 2 - extent.x * zoom,
    y: (viewport.height - extent.h * zoom) / 2 - extent.y * zoom,
  };
}

function delay(ms) {
  return new Promise((resolvePromise) => setTimeout(resolvePromise, ms));
}

function probeDuration(path) {
  const available = spawnSync("ffprobe", ["-version"], { stdio: "ignore" });
  if (available.status !== 0) {
    return null;
  }
  const output = execFileSync(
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
  ).trim();
  const duration = Number(output);
  return Number.isFinite(duration) ? duration : null;
}

async function recordZoomVideo(browser, base, { scene, focus }) {
  const tempDir = mkdtempSync(join(tmpdir(), "tessera-scene-capture-"));
  const context = await browser.newContext({
    viewport: { width: WIDTH, height: HEIGHT },
    deviceScaleFactor: 1,
    recordVideo: { dir: tempDir, size: { width: WIDTH, height: HEIGHT } },
  });
  const startedAt = Date.now();
  let page;
  try {
    const url = harnessUrl(base, undefined);
    page = await context.newPage();
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.goto(url, { waitUntil: "load" });
    await page.waitForFunction(() => window.__TESSERA_READY__ === true, null, {
      timeout: 30_000,
    });
    const video = page.video();
    if (!video) {
      throw new Error("Playwright did not start video recording");
    }
    await delay(300);

    const fit = fitCamera(scene.extent, { width: WIDTH, height: HEIGHT - 40 }, 40);
    const focusX = focus.x * fit.zoom + fit.x;
    const focusY = 40 + focus.y * fit.zoom + fit.y;
    const startX = clamp(focusX, 110, WIDTH - 110);
    const startY = clamp(focusY, 150, HEIGHT - 110);
    const centerX = WIDTH / 2;
    const centerY = 40 + (HEIGHT - 40) / 2;

    // Real mouse wheel zooms around the focus crate, keeping it under the cursor.
    await page.mouse.move(startX, startY);
    await delay(150);
    for (let step = 0; step < 10; step += 1) {
      await page.mouse.wheel(0, -160);
      await delay(60);
    }
    await delay(150);

    // Real drag pans the focus crate to the viewport centre.
    await page.mouse.move(startX, startY);
    await page.mouse.down();
    for (let step = 1; step <= 12; step += 1) {
      const t = step / 12;
      await page.mouse.move(
        startX + (centerX - startX) * t,
        startY + (centerY - startY) * t,
      );
      await delay(35);
    }
    await page.mouse.up();
    await delay(200);

    // A small drag excursion, then back to the focus point.
    await page.mouse.move(centerX, centerY);
    await page.mouse.down();
    await page.mouse.move(centerX - 80, centerY - 45);
    await delay(90);
    await page.mouse.move(centerX + 60, centerY + 35);
    await delay(90);
    await page.mouse.up();
    await page.mouse.move(centerX, centerY);
    await page.mouse.down();
    for (let step = 1; step <= 12; step += 1) {
      const t = step / 12;
      await page.mouse.move(
        centerX + (startX - centerX) * t,
        centerY + (startY - centerY) * t,
      );
      await delay(35);
    }
    await page.mouse.up();
    await delay(120);

    // Real wheel zooms back out toward the fit view.
    await page.mouse.move(startX, startY);
    for (let step = 0; step < 10; step += 1) {
      await page.mouse.wheel(0, 160);
      await delay(60);
    }
    await delay(300);
    const elapsed = Date.now() - startedAt;
    if (elapsed < 2400) {
      await delay(2400 - elapsed);
    }
    if (errors.length > 0) {
      throw new Error(`page error during video: ${errors.join("; ")}`);
    }
    await page.close();
    await context.close();
    const tempPath = await video.path();
    if (!existsSync(tempPath) || statSync(tempPath).size === 0) {
      throw new Error("Playwright video was not written");
    }

    const ffmpegAvailable = spawnSync("ffmpeg", ["-version"], { stdio: "ignore" }).status === 0;
    let output;
    if (ffmpegAvailable) {
      output = join(uiDir, "repo-zoom.mp4");
      try {
        execFileSync(
          "ffmpeg",
          [
            "-y",
            "-v",
            "error",
            "-i",
            tempPath,
            "-an",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "28",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            output,
          ],
          { stdio: "pipe" },
        );
      } catch (error) {
        throw new Error(
          `ffmpeg conversion failed: ${error instanceof Error ? error.message : String(error)}`,
        );
      }
    } else {
      output = join(uiDir, "repo-zoom.webm");
      copyFileSync(tempPath, output);
    }
    if (!existsSync(output) || statSync(output).size === 0) {
      throw new Error("video output is missing or empty");
    }
    const duration = probeDuration(output);
    if (duration !== null && duration < 2.0) {
      throw new Error(`video is too short: ${duration.toFixed(2)}s (need ≥ 2s)`);
    }
    if (duration === null && Date.now() - startedAt < 2000) {
      throw new Error("video recording lasted under 2s");
    }
    console.log(
      `Wrote ${output} (${duration === null ? "≥2.0" : duration.toFixed(2)}s, ${ffmpegAvailable ? "mp4 via ffmpeg" : "webm fallback"})`,
    );
    return output;
  } catch (error) {
    await context.close().catch(() => {});
    throw error;
  } finally {
    rmSync(tempDir, { recursive: true, force: true });
  }
}

async function runLevelCheck() {
  if (!existsSync(join(dist, "index.html"))) {
    throw new Error(`webview bundle not found at ${dist}; run pnpm -C packages/webview build`);
  }
  const baseScene = JSON.parse(
    readFileSync(join(root, "fixtures", "scene-module.json"), "utf8"),
  );
  const sceneFor = (level) => ({ ...baseScene, level });
  const browser = await chromium.launch({ args: ["--allow-file-access-from-files"] });
  try {
    const page = await browser.newPage({ viewport: { width: WIDTH, height: HEIGHT }, deviceScaleFactor: 1 });
    const errors = [];
    page.on("pageerror", (error) => errors.push(error.message));
    await page.addInitScript(() => {
      window.__tesseraPosted = [];
      window.acquireVsCodeApi = () => ({
        postMessage: (message) => window.__tesseraPosted.push(message),
      });
    });
    await page.goto(pathToFileURL(join(dist, "index.html")).href, { waitUntil: "load" });
    await page.waitForFunction(
      () => window.__tesseraPosted?.some((message) => message.type === "ready"),
      null,
      { timeout: 15_000 },
    );
    await page.evaluate((scene) => window.postMessage({ type: "scene", scene }, "*"), sceneFor("module"));
    await page.waitForFunction(() => window.__TESSERA_READY__ === true, null, {
      timeout: 30_000,
    });
    const active = await page
      .locator('.topbar__level[aria-selected="true"]')
      .getAttribute("data-level");
    if (active !== "module") {
      throw new Error(`expected module tab active, got ${active}`);
    }
    await page.waitForFunction(
      () => window.__tesseraPosted.some((message) => message.type === "camera/changed"),
      null,
      { timeout: 10_000 },
    );
    const initialCamera = await page.evaluate(() => {
      const messages = window.__tesseraPosted.filter((message) => message.type === "camera/changed");
      return messages.at(-1).camera;
    });
    await page.evaluate(() => {
      window.__tesseraPosted = [];
    });
    await page.locator('.topbar__level[data-level="package"]').click();
    await page.waitForFunction(() => {
      const messages = window.__tesseraPosted;
      const level = messages.find((message) => message.type === "level/changed");
      const camera = messages.find((message) => message.type === "camera/changed");
      return (
        level?.level === "package" &&
        camera &&
        Math.abs(camera.camera.zoom - 0.40) < 1e-6
      );
    });
    const clicked = await page.evaluate(() => window.__tesseraPosted);
    const clickedCamera = clicked.find((message) => message.type === "camera/changed").camera;
    if (
      Math.abs(clickedCamera.x - initialCamera.x) > 1e-6 ||
      Math.abs(clickedCamera.y - initialCamera.y) > 1e-6
    ) {
      throw new Error(
        `tab click did not preserve the viewport centre: ${JSON.stringify({ initialCamera, clickedCamera })}`,
      );
    }
    const filteredPackage = {
      ...sceneFor("package"),
      nodes: baseScene.nodes.slice(0, 12),
      edges: baseScene.edges.slice(0, 3),
    };
    await page.evaluate(
      (scene) => window.postMessage({ type: "scene", scene }, "*"),
      filteredPackage,
    );
    await page.waitForFunction(
      () =>
        document.querySelector('.topbar__level[aria-selected="true"]')?.dataset.level ===
        "package",
    );
    await page.waitForFunction(() => window.__TESSERA_READY__ === true, null, {
      timeout: 30_000,
    });
    await delay(80);
    const meta = await page.locator(".topbar__meta").textContent();
    const expectedMeta = `${baseScene.nodes.length} blocks · ${baseScene.edges.length} wires`;
    if (meta !== expectedMeta) {
      throw new Error(`topbar totals changed on a filtered scene: ${meta} vs ${expectedMeta}`);
    }
    await page.evaluate(() => {
      window.__tesseraPosted = [];
    });
    await page.keyboard.press("Control+1");
    await page.waitForFunction(() => {
      const messages = window.__tesseraPosted;
      const level = messages.find((message) => message.type === "level/changed");
      const camera = messages.find((message) => message.type === "camera/changed");
      return (
        level?.level === "architecture" &&
        camera &&
        Math.abs(camera.camera.zoom - 0.12) < 1e-6
      );
    });
    await page.evaluate(
      (scene) => window.postMessage({ type: "scene", scene }, "*"),
      sceneFor("architecture"),
    );
    await page.waitForFunction(
      () =>
        document.querySelector('.topbar__level[aria-selected="true"]')?.dataset.level ===
        "architecture",
    );
    if (errors.length > 0) {
      throw new Error(`page error during level check: ${errors.join("; ")}`);
    }
    console.log(
      "browser level check passed: Package click posted level/changed package + camera zoom 0.40 with preserved centre; active tab follows scene level; filtered scene kept 38/12 totals; Ctrl+1 posted architecture + 0.12",
    );
  } finally {
    await browser.close();
  }
}

async function main() {
  const options = parseArgs(process.argv.slice(2));
  if (options.checkLevels) {
    await runLevelCheck();
    return;
  }
  if (!existsSync(options.folder)) {
    throw new Error(`folder not found: ${options.folder}`);
  }
  if (!existsSync(binary)) {
    throw new Error(`engine binary not found at ${binary}; run cargo build --workspace`);
  }
  if (!existsSync(join(dist, "index.html"))) {
    throw new Error(`webview bundle not found at ${dist}; run pnpm -C packages/webview build`);
  }

  const { moduleScene: scene, stats, focus = null, lod } = await fetchScenesFromEngine(
    options.folder,
    options.focus,
  );
  const crateCount = scene.nodes.filter((node) => node.kind === "crate").length;
  if (stats) {
    const byKind = stats.byKind ?? {};
    console.log(
      `indexed ${options.folder}: ${stats.nodes} nodes, ${stats.edges} edges, ${stats.files} files, ${byKind.crate ?? 0} crates, ${byKind.workspace ?? 0} workspace`,
    );
  }
  console.log(
    `scene: ${scene.nodes.length} visible blocks, ${scene.edges.length} wires, ${crateCount} visible crates`,
  );
  const focusPoint = focusFor(scene, options.focus);
  console.log(`focus: ${focusPoint.label} at (${focusPoint.x.toFixed(1)}, ${focusPoint.y.toFixed(1)})`);
  const aggregateCount = (entry) => entry.scene.aggregates?.length ?? 0;
  const codeCardCount = lod.code.scene.nodes.filter(
    (node) => Array.isArray(node.codeLines) && node.codeLines.length > 0,
  ).length;
  console.log(
    `LOD scenes: architecture ${lod.architecture.scene.nodes.length} blocks / ${lod.architecture.scene.edges.length} wires / ${aggregateCount(lod.architecture)} aggregates, package ${lod.package.scene.nodes.length} blocks / ${lod.package.scene.edges.length} wires / ${aggregateCount(lod.package)} aggregates, module ${lod.module.scene.nodes.length} blocks / ${lod.module.scene.edges.length} wires, code ${lod.code.scene.nodes.length} blocks / ${lod.code.scene.edges.length} wires / ${codeCardCount} code cards`,
  );

  mkdirSync(screenshotsDir, { recursive: true });
  mkdirSync(uiDir, { recursive: true });
  const scenes = new Map([
    ["module", scene],
    ["architecture", lod.architecture.scene],
    ["package", lod.package.scene],
    ["module-anchor", lod.module.scene],
    ["code", lod.code.scene],
  ]);
  const { server, base } = await startServer(scenes);
  let browser;
  try {
    browser = await chromium.launch({ args: ["--allow-file-access-from-files"] });

    await captureStill(browser, base, {
      file: join(screenshotsDir, "repo-fit.png"),
      label: "repo-fit.png",
      camera: undefined,
      expectedNodes: scene.nodes.length,
    });
    await captureStill(browser, base, {
      file: join(screenshotsDir, "repo-closeup.png"),
      label: "repo-closeup.png",
      camera: { x: focusPoint.x, y: focusPoint.y, zoom: 0.55 },
      expectedNodes: scene.nodes.length,
    });
    for (const item of options.zooms) {
      const file = join(screenshotsDir, `repo-z${item.token}.png`);
      if (item.kind === "fit") {
        await captureStill(browser, base, {
          file,
          label: `repo-z${item.token}.png`,
          camera: undefined,
          expectedNodes: scene.nodes.length,
        });
      } else if (item.zoom >= 1.1) {
        // Code band zoom stills use the Code LOD scene/code cards.
        await captureStill(browser, base, {
          file,
          label: `repo-z${item.token}.png`,
          camera: { x: lod.code.camera.x, y: lod.code.camera.y, zoom: item.zoom },
          expectedNodes: lod.code.scene.nodes.length,
          sceneKey: "code",
        });
      } else {
        await captureStill(browser, base, {
          file,
          label: `repo-z${item.token}.png`,
          camera: { x: focusPoint.x, y: focusPoint.y, zoom: item.zoom },
          expectedNodes: scene.nodes.length,
        });
      }
    }
    const lodStills = [
      ["architecture", "repo-architecture.png"],
      ["package", "repo-package.png"],
      ["module", "repo-module.png"],
      ["code", "repo-code.png"],
    ];
    for (const [level, filename] of lodStills) {
      const entry = lod[level];
      if ((level === "architecture" || level === "package") && entry.scene.edges.length !== 0) {
        throw new Error(`${level} scene should expose aggregates instead of member wires`);
      }
      await captureStill(browser, base, {
        file: join(screenshotsDir, filename),
        label: filename,
        camera: entry.camera,
        expectedNodes: entry.scene.nodes.length,
        sceneKey: level === "module" ? "module-anchor" : level,
      });
    }
    await recordZoomVideo(browser, base, { scene, focus: focusPoint });
  } finally {
    if (browser) {
      await browser.close().catch(() => {});
    }
    server.closeAllConnections?.();
    await new Promise((resolvePromise) => server.close(() => resolvePromise()));
  }
}

main().catch((error) => {
  console.error(`scene-capture: ${error instanceof Error ? error.message : String(error)}`);
  process.exitCode = 1;
});
