import type { CameraState, GraphScene, SceneLevel } from "@tessera/protocol";
import { useEffect, useRef, type ReactElement } from "react";

import { LevelTabs } from "./LevelTabs.js";
import { LEVELS, LEVEL_ANCHORS, levelForZoom } from "./levels.js";
import { sceneSummaryCounts } from "./palette.js";
import { mountCanvas, type RendererHandle } from "./renderer.js";

export interface AppProps {
  scene: GraphScene;
  initialCamera?: CameraState;
  onCameraChanged?: (camera: CameraState) => void;
  onLevelChange?: (level: SceneLevel) => void;
  /** Whole-scene totals from the first uncameraed scene (hosted mode). */
  totals?: { nodes: number; edges: number };
}

export function App({
  scene,
  initialCamera,
  onCameraChanged,
  onLevelChange,
  totals,
}: AppProps): ReactElement {
  const host = useRef<HTMLDivElement>(null);
  const handleRef = useRef<RendererHandle | undefined>(undefined);
  const requestedLevelRef = useRef<SceneLevel>(scene.level);
  const camera = useRef(onCameraChanged);
  const levelChange = useRef(onLevelChange);
  const selectLevelRef = useRef<(level: SceneLevel) => void>(() => {});
  camera.current = onCameraChanged;
  levelChange.current = onLevelChange;

  useEffect(() => {
    if (!host.current) {
      return;
    }
    requestedLevelRef.current = scene.level;
    let mounted: RendererHandle | undefined;
    let cancelled = false;

    mountCanvas(host.current, scene, {
      initialCamera,
      onCameraChanged: (state) => {
        camera.current?.(state);
        const next = levelForZoom(state.zoom, requestedLevelRef.current);
        if (next !== requestedLevelRef.current) {
          requestedLevelRef.current = next;
          levelChange.current?.(next);
        }
      },
    }).then((canvas) => {
      if (cancelled) {
        canvas.destroy();
        return;
      }
      mounted = canvas;
      handleRef.current = canvas;
    });

    return () => {
      cancelled = true;
      if (handleRef.current === mounted) {
        handleRef.current = undefined;
      }
      mounted?.destroy();
    };
  }, [scene]);

  const selectLevel = (level: SceneLevel): void => {
    const handle = handleRef.current;
    if (handle) {
      // setAnchor triggers render -> onCameraChanged -> level follow with the
      // new zoom, so the level change and camera message stay ordered.
      handle.setAnchor(LEVEL_ANCHORS[level]);
      return;
    }
    if (requestedLevelRef.current !== level) {
      requestedLevelRef.current = level;
      levelChange.current?.(level);
    }
  };
  selectLevelRef.current = selectLevel;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent): void => {
      if (event.altKey || (!event.ctrlKey && !event.metaKey)) {
        return;
      }
      const index = ["1", "2", "3", "4"].indexOf(event.key);
      if (index < 0) {
        return;
      }
      event.preventDefault();
      selectLevelRef.current(LEVELS[index]);
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const summary = sceneSummaryCounts(
    totals?.nodes ?? scene.nodes.length,
    totals?.edges ?? scene.edges.length,
  );

  return (
    <div className="shell">
      <header className="topbar">
        <span className="topbar__title">Tessera</span>
        <LevelTabs active={scene.level} onSelect={selectLevel} />
        <span className="topbar__meta">{summary}</span>
        <span className="topbar__spacer" />
        <span className="topbar__hint">drag to pan · scroll to zoom</span>
      </header>
      <div className="canvas" ref={host} />
    </div>
  );
}
