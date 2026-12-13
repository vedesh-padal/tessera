import type { GraphScene } from "@tessera/protocol";
import { useEffect, useRef, useState, type ReactElement } from "react";

import sceneJson from "../../../fixtures/scene-module.json";
import { sceneSummary } from "./palette.js";
import { mountCanvas, type RendererHandle } from "./renderer.js";

const scene = sceneJson as unknown as GraphScene;

export function App(): ReactElement {
  const host = useRef<HTMLDivElement>(null);
  const [summary, setSummary] = useState("");

  useEffect(() => {
    if (!host.current) {
      return;
    }
    let handle: RendererHandle | undefined;
    let cancelled = false;

    mountCanvas(host.current, scene).then((mounted) => {
      if (cancelled) {
        mounted.destroy();
        return;
      }
      handle = mounted;
      setSummary(sceneSummary(scene));
    });

    return () => {
      cancelled = true;
      handle?.destroy();
    };
  }, []);

  return (
    <div className="shell">
      <header className="topbar">
        <span className="topbar__title">Tessera</span>
        <span className="topbar__pill">Module</span>
        <span className="topbar__meta">{summary}</span>
        <span className="topbar__spacer" />
        <span className="topbar__hint">drag to pan · scroll to zoom</span>
      </header>
      <div className="canvas" ref={host} />
    </div>
  );
}
