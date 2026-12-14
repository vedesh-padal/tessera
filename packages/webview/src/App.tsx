import type { CameraState, GraphScene } from "@tessera/protocol";
import { useEffect, useRef, useState, type ReactElement } from "react";

import { sceneSummary } from "./palette.js";
import { mountCanvas, type RendererHandle } from "./renderer.js";

export interface AppProps {
  scene: GraphScene;
  initialCamera?: CameraState;
  onCameraChanged?: (camera: CameraState) => void;
}

export function App({ scene, initialCamera, onCameraChanged }: AppProps): ReactElement {
  const host = useRef<HTMLDivElement>(null);
  const camera = useRef(onCameraChanged);
  const [summary, setSummary] = useState("");
  camera.current = onCameraChanged;

  useEffect(() => {
    if (!host.current) {
      return;
    }
    let handle: RendererHandle | undefined;
    let cancelled = false;

    mountCanvas(host.current, scene, {
      initialCamera,
      onCameraChanged: (state) => camera.current?.(state),
    }).then((mounted) => {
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
  }, [scene]);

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
