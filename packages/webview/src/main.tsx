import type { GraphScene } from "@tessera/protocol";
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

  const requested = new URLSearchParams(window.location.search).get("theme");
  if (requested === "light" || requested === "dark" || requested === "hc") {
    applyTheme(requested);
  }

  // Harness only: the hosted webview waits for the extension's scene instead.
  const module = await import("../../../fixtures/scene-module.json");
  const scene = module.default as unknown as GraphScene;
  createRoot(root).render(<App scene={scene} />);
}

void start(host);
