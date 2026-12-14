import { nodeKindStyle } from "@tessera/design";
import type {
  CameraState,
  Confidence,
  GraphScene,
  SceneEdge,
  SceneLevel,
  SceneNode,
} from "@tessera/protocol";
// Install Pixi's no-eval polyfills before the renderer: the webview CSP forbids eval.
import "pixi.js/unsafe-eval";
import { Application, Container, Graphics, Text, Texture, TilingSprite } from "pixi.js";

import {
  cameraFromState,
  clampZoom,
  fitCamera,
  screenToWorld,
  zoomAt,
  type Camera,
} from "./camera.js";
import { cssVar, hueColor, themeOf, type Theme } from "./palette.js";

declare global {
  interface Window {
    __TESSERA_READY__?: boolean;
    __TESSERA_STATS__?: { nodes: number; edges: number };
    __TESSERA_VIEW__?: { zoom: number; level: SceneLevel };
    __TESSERA_PAN_STEP__?: (dx: number, dy: number) => void;
  }
}

export interface RendererHandle {
  /** Moves zoom to a band anchor while preserving the viewport-centre world point. */
  setAnchor(zoom: number): void;
  destroy(): void;
}

export interface RendererOptions {
  /** Preserve the camera when a filtered scene replaces the first one. */
  initialCamera?: CameraState;
  /** Hosted mode forwards the camera to the extension (`06 §10.2`). */
  onCameraChanged?: (camera: CameraState) => void;
}

/** World units reserved for a container header (`tess-layout` uses the same values). */
const HEADER = 24;
const ARCHITECTURE_HEADER = 480;
const PACKAGE_HEADER = 36;
const ARCH_TICK_WIDTH = 36;
const ARCH_TICK_GAP = 10;
const ARCH_TICK_HEIGHT = 64;
const ARCH_TICK_X = 80;
const ARCH_TICK_Y = 310;
/** Screen-space padding inside a block's title row. */
const PAD = 8;
/** Screen-space dot-grid pitch. */
const GRID = 24;

const EDGE_STYLE: Record<Confidence, { alpha: number; dash: [number, number] | null; width: number }> = {
  exact: { alpha: 0.65, dash: null, width: 1.5 },
  resolved: { alpha: 0.5, dash: null, width: 1.0 },
  syntactic: { alpha: 0.45, dash: [8, 3], width: 1.0 },
  heuristic: { alpha: 0.3, dash: [2, 3], width: 1.0 },
};

function colorOf(value: string, fallback: number): number {
  const match = /^#([0-9a-f]{6})$/i.exec(value.trim());
  return match ? Number.parseInt(match[1], 16) : fallback;
}

/** A 24 px tile with one antialiased dot; tinted and scrolled by the camera. */
function dotTexture(): Texture {
  const canvas = document.createElement("canvas");
  canvas.width = GRID;
  canvas.height = GRID;
  const context = canvas.getContext("2d");
  if (context) {
    context.fillStyle = "#ffffff";
    context.beginPath();
    context.arc(GRID / 2, GRID / 2, 1.1, 0, Math.PI * 2);
    context.fill();
  }
  const texture = Texture.from(canvas);
  texture.source.style.addressMode = "repeat";
  return texture;
}

function fontFor(zoom: number, level: SceneLevel): number {
  const minimum = level === "package" ? 11 : 9;
  return Math.max(minimum, Math.min(13, Math.round(10 * Math.sqrt(zoom))));
}

function headerWorldFor(level: SceneLevel): number {
  if (level === "architecture") {
    return ARCHITECTURE_HEADER;
  }
  if (level === "package") {
    return PACKAGE_HEADER;
  }
  return HEADER;
}

function fitText(label: Text, full: string, maxWidth: number): void {
  if (maxWidth <= 0) {
    label.text = "";
    return;
  }
  if (label.text === full && label.width <= maxWidth) {
    return;
  }
  label.text = full;
  if (label.width <= maxWidth) {
    return;
  }
  let low = 0;
  let high = full.length;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    label.text = `${full.slice(0, mid)}…`;
    if (label.width <= maxWidth) {
      low = mid;
    } else {
      high = mid - 1;
    }
  }
  label.text = low > 0 ? `${full.slice(0, low)}…` : "";
}

interface Curve {
  point(t: number): { x: number; y: number };
  tangent(t: number): { x: number; y: number };
}

function curveOf(points: number[][]): Curve {
  if (points.length !== 4) {
    const polyline = points.map(([x, y]) => ({ x, y }));
    return {
      point(t) {
        const at = Math.min(polyline.length - 1, Math.max(0, t * (polyline.length - 1)));
        const index = Math.min(polyline.length - 2, Math.floor(at));
        const mix = at - index;
        return {
          x: polyline[index].x + (polyline[index + 1].x - polyline[index].x) * mix,
          y: polyline[index].y + (polyline[index + 1].y - polyline[index].y) * mix,
        };
      },
      tangent(t) {
        const at = Math.min(polyline.length - 1, Math.max(0, t * (polyline.length - 1)));
        const index = Math.min(polyline.length - 2, Math.floor(at));
        return {
          x: polyline[index + 1].x - polyline[index].x,
          y: polyline[index + 1].y - polyline[index].y,
        };
      },
    };
  }

  const [p0, p1, p2, p3] = points;
  return {
    point(t) {
      const u = 1 - t;
      return {
        x: u * u * u * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t * t * t * p3[0],
        y: u * u * u * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t * t * t * p3[1],
      };
    },
    tangent(t) {
      const u = 1 - t;
      return {
        x: 3 * u * u * (p1[0] - p0[0]) + 6 * u * t * (p2[0] - p1[0]) + 3 * t * t * (p3[0] - p2[0]),
        y: 3 * u * u * (p1[1] - p0[1]) + 6 * u * t * (p2[1] - p1[1]) + 3 * t * t * (p3[1] - p2[1]),
      };
    },
  };
}

function drawWire(
  graphics: Graphics,
  edge: SceneEdge,
  color: number,
  alpha: number,
  width: number,
  dash: [number, number] | null,
): void {
  const curve = curveOf(edge.points);
  const segments = 24;
  const points: number[][] = [];
  for (let index = 0; index <= segments; index += 1) {
    const point = curve.point(index / segments);
    points.push([point.x, point.y]);
  }

  if (!dash) {
    graphics.moveTo(points[0][0], points[0][1]);
    for (const [x, y] of points.slice(1)) {
      graphics.lineTo(x, y);
    }
    graphics.stroke({ color, alpha, width, cap: "round", join: "round" });
    return;
  }

  let [on, off] = dash;
  let remaining = on;
  let drawing = true;
  for (let index = 1; index < points.length; index += 1) {
    let ax = points[index - 1][0];
    let ay = points[index - 1][1];
    const bx = points[index][0];
    const by = points[index][1];
    let length = Math.hypot(bx - ax, by - ay);
    while (length > 1e-6) {
      const step = Math.min(length, remaining);
      const mix = step / length;
      const nx = ax + (bx - ax) * mix;
      const ny = ay + (by - ay) * mix;
      if (drawing) {
        graphics.moveTo(ax, ay);
        graphics.lineTo(nx, ny);
      }
      ax = nx;
      ay = ny;
      length -= step;
      remaining -= step;
      if (remaining <= 1e-6) {
        drawing = !drawing;
        remaining = drawing ? on : off;
      }
    }
  }
  graphics.stroke({ color, alpha, width, cap: "butt" });
}

function drawArrow(
  graphics: Graphics,
  edge: SceneEdge,
  color: number,
  alpha: number,
  size: number,
): void {
  const curve = curveOf(edge.points);
  const tip = curve.point(0.88);
  const tangent = curve.tangent(0.88);
  const length = Math.hypot(tangent.x, tangent.y) || 1;
  const ux = tangent.x / length;
  const uy = tangent.y / length;
  const backX = tip.x - ux * size;
  const backY = tip.y - uy * size;
  const half = size * 0.45;
  graphics.moveTo(tip.x, tip.y);
  graphics.lineTo(backX - uy * half, backY + ux * half);
  graphics.lineTo(backX + uy * half, backY - ux * half);
  graphics.closePath();
  graphics.fill({ color, alpha });
}

/** Mounts the LOD canvas: blocks/cards, containers, wires, labels, pan and zoom. */
export async function mountCanvas(
  host: HTMLElement,
  scene: GraphScene,
  options: RendererOptions = {},
): Promise<RendererHandle> {
  const theme = themeOf();
  const app = new Application();
  await app.init({
    width: Math.max(1, host.clientWidth),
    height: Math.max(1, host.clientHeight),
    background: cssVar("--tessera-bg-canvas", "#1e1e1e"),
    antialias: true,
    autoDensity: true,
    autoStart: false,
    preserveDrawingBuffer: true,
    preference: "webgl",
    resolution: Math.min(window.devicePixelRatio || 1, 2),
  });
  host.appendChild(app.canvas);

  const foreground = colorOf(cssVar("--vscode-foreground", "#cccccc"), 0xcccccc);
  const muted = colorOf(cssVar("--vscode-descriptionForeground", "#9d9d9d"), 0x9d9d9d);
  const ok = colorOf(cssVar("--vscode-testing-iconPassed", "#3fb950"), 0x3fb950);
  const mono = cssVar("--tessera-font-mono", "monospace");

  const grid = new TilingSprite({
    texture: dotTexture(),
    width: app.screen.width,
    height: app.screen.height,
  });
  grid.tint = foreground;
  grid.alpha = theme === "hc" ? 0.2 : 0.08;
  app.stage.addChild(grid);

  const world = new Container();
  app.stage.addChild(world);

  const containerGraphics = new Graphics();
  const edgeGraphics = new Graphics();
  const leafGraphics = new Graphics();
  world.addChild(containerGraphics, edgeGraphics, leafGraphics);

  const labelLayer = new Container();
  app.stage.addChild(labelLayer);

  const byId = new Map(scene.nodes.map((node) => [node.id, node]));
  const parents = new Set(
    scene.nodes.map((node) => node.parentId).filter((id): id is string => Boolean(id)),
  );
  const childCount = new Map<string, number>();
  for (const node of scene.nodes) {
    if (node.parentId) {
      childCount.set(node.parentId, (childCount.get(node.parentId) ?? 0) + 1);
    }
  }
  const ordered = [...scene.nodes].sort((left, right) => left.depth - right.depth);

  interface LabelEntry {
    node: SceneNode;
    text: Text;
    count: Text | null;
    meta: Text | null;
    full: string;
    font: number;
  }

  const labels: LabelEntry[] = [];
  for (const node of ordered) {
    const style = nodeKindStyle[node.kind];
    const text = new Text({
      text: "",
      resolution: Math.min(window.devicePixelRatio || 1, 2),
      style: {
        fontFamily: mono,
        fontSize: 10,
        fontWeight: "600",
        fill: foreground,
        lineHeight: 12,
      },
    });
    labelLayer.addChild(text);
    let count: Text | null = null;
    if (parents.has(node.id)) {
      count = new Text({
        text: "",
        resolution: Math.min(window.devicePixelRatio || 1, 2),
        anchor: { x: 1, y: 0.5 },
        style: {
          fontFamily: mono,
          fontSize: 9,
          fontWeight: "400",
          fill: muted,
          lineHeight: 11,
        },
      });
      labelLayer.addChild(count);
    }
    let meta: Text | null = null;
    if (scene.level === "architecture" && node.fileCount !== undefined && node.fileCount !== null) {
      meta = new Text({
        text: "",
        resolution: Math.min(window.devicePixelRatio || 1, 2),
        style: {
          fontFamily: mono,
          fontSize: 9,
          fontWeight: "400",
          fill: foreground,
          lineHeight: 11,
        },
      });
      labelLayer.addChild(meta);
    }
    labels.push({
      node,
      text,
      count,
      meta,
      full: `${style.glyph} ${node.name}`,
      font: 0,
    });
  }

  const drawNode = (
    graphics: Graphics,
    node: SceneNode,
    zoom: number,
    level: SceneLevel,
  ): void => {
    const style = nodeKindStyle[node.kind];
    const hue = hueColor(node.kind, theme);
    const isContainer = parents.has(node.id);
    const radius = isContainer ? 8 : 5;
    const border = (theme === "hc" ? Math.max(2, style.border) : style.border) / zoom;
    const fillAlpha = theme === "hc" ? 0.16 : style.tint * (isContainer ? 0.75 : 1);
    const borderAlpha = theme === "hc" ? 1 : 0.22 + style.tint;

    graphics
      .roundRect(node.x, node.y, node.w, node.h, radius)
      .fill({ color: hue, alpha: fillAlpha })
      .stroke({ color: hue, width: border, alpha: borderAlpha });

    const headerWorld = headerWorldFor(level);
    if (level === "architecture" || level === "package") {
      if (node.h > headerWorld + 2) {
        graphics
          .moveTo(node.x + 2, node.y + headerWorld)
          .lineTo(node.x + node.w - 2, node.y + headerWorld)
          .stroke({
            color: hue,
            width: (theme === "hc" ? 1.5 : 1) / zoom,
            alpha: theme === "hc" ? 0.8 : 0.28,
          });
      }
    } else if (isContainer) {
      graphics
        .moveTo(node.x + 2, node.y + HEADER)
        .lineTo(node.x + node.w - 2, node.y + HEADER)
        .stroke({
          color: hue,
          width: (theme === "hc" ? 1.5 : 1) / zoom,
          alpha: theme === "hc" ? 0.8 : 0.28,
        });
    }

    if (level === "architecture" && node.density && node.density.length > 0) {
      let x = node.x + ARCH_TICK_X;
      const y = node.y + ARCH_TICK_Y;
      for (const kind of node.density.slice(0, 12)) {
        const color = theme === "hc" ? 0xffffff : hueColor(kind, theme);
        graphics.rect(x, y, ARCH_TICK_WIDTH, ARCH_TICK_HEIGHT).fill({ color, alpha: 0.9 });
        x += ARCH_TICK_WIDTH + ARCH_TICK_GAP;
      }
    }

    if (node.flags.isTest) {
      graphics
        .roundRect(node.x + 2, node.y + 2, 2.5 / zoom, node.h - 4, 1)
        .fill({ color: ok, alpha: 0.9 });
    }
  };

  const drawScene = (zoom: number): void => {
    containerGraphics.clear();
    edgeGraphics.clear();
    leafGraphics.clear();

    for (const node of ordered) {
      drawNode(
        parents.has(node.id) ? containerGraphics : leafGraphics,
        node,
        zoom,
        scene.level,
      );
    }

    for (const edge of scene.edges) {
      const source = byId.get(edge.from);
      if (!source || edge.points.length < 2) {
        continue;
      }
      const style = EDGE_STYLE[edge.confidence];
      const color = theme === "hc" ? 0xffffff : hueColor(source.kind, theme);
      const alpha = theme === "hc" ? 1 : style.alpha;
      const width = (theme === "hc" ? 2 : style.width) / zoom;
      const dash =
        style.dash && edge.kind !== "contains" && edge.kind !== "declares"
          ? ([style.dash[0] / zoom, style.dash[1] / zoom] as [number, number])
          : null;
      drawWire(edgeGraphics, edge, color, alpha, width, dash);
      if (edge.kind !== "imports" && edge.kind !== "contains" && edge.kind !== "declares") {
        drawArrow(edgeGraphics, edge, color, theme === "hc" ? 1 : Math.min(1, alpha + 0.2), 7 / zoom);
      }
    }
  };

  const initial = options.initialCamera;
  let camera: Camera = initial
    ? cameraFromState(initial, { width: app.screen.width, height: app.screen.height })
    : fitCamera(scene.extent, { width: app.screen.width, height: app.screen.height }, 40);
  let drawnZoom = camera.zoom;
  let lastCameraKey = "";

  const cameraState = (): CameraState => ({
    x: (app.screen.width / 2 - camera.x) / camera.zoom,
    y: (app.screen.height / 2 - camera.y) / camera.zoom,
    zoom: camera.zoom,
    viewport: { width: app.screen.width, height: app.screen.height },
    dpr: window.devicePixelRatio || 1,
  });

  const updateLabels = (): void => {
    const zoom = camera.zoom;
    const level = scene.level;
    const font = fontFor(zoom, level);
    const width = app.screen.width;
    const height = app.screen.height;
    const headerWorld = headerWorldFor(level);
    const header = headerWorld * zoom;

    for (const entry of labels) {
      const { node, text, count, meta } = entry;
      const left = node.x * zoom + camera.x;
      const top = node.y * zoom + camera.y;
      const right = left + node.w * zoom;
      const bottom = top + node.h * zoom;
      const onScreen = right > 0 && left < width && bottom > 0 && top < height;
      const visible = onScreen && header >= font + 1 && node.w * zoom >= 28;

      text.visible = visible;
      if (!visible) {
        if (count) {
          count.visible = false;
        }
        if (meta) {
          meta.visible = false;
        }
        continue;
      }

      if (entry.font !== font) {
        entry.font = font;
        text.style.fontSize = font;
        text.style.lineHeight = Math.round(font * 1.2);
        if (count) {
          count.style.fontSize = Math.max(9, font - 1);
          count.style.lineHeight = Math.round(Math.max(9, font - 1) * 1.2);
        }
        if (meta) {
          const metaFont = Math.max(9, font - 1);
          meta.style.fontSize = metaFont;
          meta.style.lineHeight = Math.round(metaFont * 1.2);
        }
      }

      const countWidth = count ? count.width + 6 : 0;
      const maxWidth = node.w * zoom - PAD * 2 - countWidth;
      const full = maxWidth < 56 ? node.name : entry.full;
      fitText(text, full, maxWidth);
      const nameY = level === "architecture" ? top + header * 0.16 : top + (header - text.height) / 2;
      text.position.set(left + PAD, nameY);

      if (count) {
        count.text = String(childCount.get(node.id) ?? 0);
        count.visible = maxWidth > 64;
        count.position.set(
          right - PAD,
          level === "architecture" ? nameY + text.height / 2 : top + header / 2,
        );
      }
      if (meta) {
        meta.visible = true;
        const deps = node.metrics.fanIn + node.metrics.fanOut;
        const fullMeta = `${node.fileCount ?? 0} files · ${deps} deps`;
        fitText(meta, fullMeta, node.w * zoom - PAD * 2);
        meta.position.set(left + PAD, top + header * 0.38);
      }
    }
  };

  const render = (): void => {
    if (Math.abs(camera.zoom - drawnZoom) > 1e-9) {
      drawScene(camera.zoom);
      drawnZoom = camera.zoom;
    }
    world.position.set(camera.x, camera.y);
    world.scale.set(camera.zoom);
    grid.tilePosition.set(camera.x, camera.y);
    updateLabels();
    app.render();
    window.__TESSERA_VIEW__ = { zoom: camera.zoom, level: scene.level };

    const state = cameraState();
    const key = `${state.x},${state.y},${state.zoom},${state.viewport.width},${state.viewport.height}`;
    if (key !== lastCameraKey) {
      lastCameraKey = key;
      options.onCameraChanged?.(state);
    }
  };

  const resize = (): void => {
    const width = Math.max(1, host.clientWidth);
    const height = Math.max(1, host.clientHeight);
    if (width === app.screen.width && height === app.screen.height) {
      return;
    }
    const centerX = (app.screen.width / 2 - camera.x) / camera.zoom;
    const centerY = (app.screen.height / 2 - camera.y) / camera.zoom;
    app.renderer.resize(width, height);
    grid.width = width;
    grid.height = height;
    camera = {
      ...camera,
      x: width / 2 - centerX * camera.zoom,
      y: height / 2 - centerY * camera.zoom,
    };
    render();
  };

  const observer = new ResizeObserver(resize);
  observer.observe(host);

  let dragging = false;
  let lastX = 0;
  let lastY = 0;

  const onPointerDown = (event: PointerEvent): void => {
    if (event.button !== 0) {
      return;
    }
    dragging = true;
    lastX = event.clientX;
    lastY = event.clientY;
    host.classList.add("is-panning");
    host.setPointerCapture(event.pointerId);
  };
  const onPointerMove = (event: PointerEvent): void => {
    if (!dragging) {
      return;
    }
    camera = {
      ...camera,
      x: camera.x + event.clientX - lastX,
      y: camera.y + event.clientY - lastY,
    };
    lastX = event.clientX;
    lastY = event.clientY;
    render();
  };
  const onPointerUp = (event: PointerEvent): void => {
    if (!dragging) {
      return;
    }
    dragging = false;
    host.classList.remove("is-panning");
    if (host.hasPointerCapture(event.pointerId)) {
      host.releasePointerCapture(event.pointerId);
    }
  };
  const onWheel = (event: WheelEvent): void => {
    event.preventDefault();
    const bounds = host.getBoundingClientRect();
    const factor = Math.pow(1.1, -event.deltaY / 100);
    camera = zoomAt(camera, event.clientX - bounds.left, event.clientY - bounds.top, factor);
    render();
  };

  host.addEventListener("pointerdown", onPointerDown);
  host.addEventListener("pointermove", onPointerMove);
  host.addEventListener("pointerup", onPointerUp);
  host.addEventListener("pointercancel", onPointerUp);
  host.addEventListener("wheel", onWheel, { passive: false });

  window.__TESSERA_PAN_STEP__ = (dx, dy) => {
    camera = { ...camera, x: camera.x + dx, y: camera.y + dy };
    render();
  };
  window.__TESSERA_STATS__ = { nodes: scene.nodes.length, edges: scene.edges.length };

  drawScene(camera.zoom);
  render();
  await new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));
  render();
  window.__TESSERA_READY__ = true;

  return {
    setAnchor(zoom: number) {
      const center = screenToWorld(camera, app.screen.width / 2, app.screen.height / 2);
      const nextZoom = clampZoom(zoom);
      camera = {
        zoom: nextZoom,
        x: app.screen.width / 2 - center.x * nextZoom,
        y: app.screen.height / 2 - center.y * nextZoom,
      };
      render();
    },
    destroy() {
      observer.disconnect();
      host.removeEventListener("pointerdown", onPointerDown);
      host.removeEventListener("pointermove", onPointerMove);
      host.removeEventListener("pointerup", onPointerUp);
      host.removeEventListener("pointercancel", onPointerUp);
      host.removeEventListener("wheel", onWheel);
      delete window.__TESSERA_READY__;
      delete window.__TESSERA_STATS__;
      delete window.__TESSERA_VIEW__;
      delete window.__TESSERA_PAN_STEP__;
      app.destroy(true, { children: true });
    },
  };
}
