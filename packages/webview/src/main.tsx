import type { CameraState, GraphScene } from "@tessera/protocol";
import { createRoot } from "react-dom/client";

import "../../design/tokens.css";
import "./harness.css";
import { App } from "./App.js";
import { applyTheme, isHosted, themeKindFromBody } from "./host.js";
import { HostedApp } from "./hosted.js";

const host = document.getElementById("root");
if (!host) {
  throw new Error("missing #root");
}

async function start(root: HTMLElement): Promise<void> {
  if (isHosted()) {
    const vscode = window.acquireVsCodeApi?.();
    if (!vscode) {
      throw new Error("acquireVsCodeApi disappeared");
    }
    applyTheme(themeKindFromBody());
    createRoot(root).render(<HostedApp postMessage={(message) => vscode.postMessage(message)} />);
    return;
  }

  const params = new URLSearchParams(window.location.search);
  const requested = params.get("theme");
  if (requested === "light" || requested === "dark" || requested === "hc") {
    applyTheme(requested);
  }

  // Harness only: the hosted webview waits for the extension's scene instead.
  let scene: GraphScene;
  const sceneUrl = params.get("scene");
  if (sceneUrl) {
    const response = await fetch(sceneUrl);
    if (!response.ok) {
      throw new Error(`scene fetch failed: ${response.status}`);
    }
    const loaded = (await response.json()) as Partial<GraphScene>;
    if (!Array.isArray(loaded.nodes) || !Array.isArray(loaded.edges)) {
      throw new Error("scene payload is not a GraphScene");
    }
    scene = loaded as GraphScene;
  } else {
    const module = await import("../../../fixtures/scene-module.json");
    scene = module.default as unknown as GraphScene;
  }

  let initialCamera: CameraState | undefined;
  const cameraParam = params.get("camera");
  if (cameraParam) {
    const [x, y, zoom] = cameraParam.split(",").map(Number);
    if ([x, y, zoom].every(Number.isFinite) && zoom > 0) {
      initialCamera = {
        x,
        y,
        zoom,
        viewport: { width: window.innerWidth, height: window.innerHeight },
        dpr: window.devicePixelRatio || 1,
      };
    }
  }

  createRoot(root).render(<App scene={scene} initialCamera={initialCamera} />);
}

void start(host);
