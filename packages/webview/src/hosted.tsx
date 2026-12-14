import type { CameraState, GraphScene, SceneLevel } from "@tessera/protocol";
import { useEffect, useRef, useState, type ReactElement } from "react";

import { App } from "./App.js";
import {
  applyTheme,
  cameraMessage,
  parseExtensionMessage,
  levelMessage,
  readyMessage,
  themeKindFromBody,
  type WebviewToExtension,
} from "./host.js";

export interface HostedAppProps {
  postMessage: (message: WebviewToExtension) => void;
}

/** Runs inside VS Code: waits for the extension's scene instead of importing the fixture. */
export function HostedApp({ postMessage }: HostedAppProps): ReactElement {
  const [scene, setScene] = useState<GraphScene | null>(null);
  const [totals, setTotals] = useState<{ nodes: number; edges: number } | undefined>(undefined);
  const [themeVersion, setThemeVersion] = useState(0);
  const camera = useRef<CameraState | undefined>(undefined);

  useEffect(() => {
    applyTheme(themeKindFromBody());
  }, []);

  useEffect(() => {
    const receive = (event: MessageEvent): void => {
      const message = parseExtensionMessage(event.data);
      if (!message) {
        return;
      }
      if (message.type === "scene") {
        setTotals((current) =>
          current ?? { nodes: message.scene.nodes.length, edges: message.scene.edges.length },
        );
        setScene(message.scene);
      } else if (message.type === "theme/changed") {
        applyTheme(message.theme.kind);
        setThemeVersion((version) => version + 1);
      }
    };

    window.addEventListener("message", receive);
    postMessage(readyMessage());
    return () => window.removeEventListener("message", receive);
  }, [postMessage]);

  if (!scene) {
    return (
      <div className="shell">
        <header className="topbar">
          <span className="topbar__title">Tessera</span>
          <span className="topbar__meta">waiting for the engine</span>
        </header>
        <div className="hosted-status">Waiting for the scene…</div>
      </div>
    );
  }

  return (
    <App
      key={themeVersion}
      scene={scene}
      initialCamera={camera.current}
      totals={totals}
      onLevelChange={(level: SceneLevel) => postMessage(levelMessage(level))}
      onCameraChanged={(state) => {
        camera.current = state;
        postMessage(cameraMessage(scene.canvasId, state));
      }}
    />
  );
}
