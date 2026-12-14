import { nodeKindStyle } from "@tessera/design";
import type {
  AggregateEdge,
  CameraState,
  Confidence,
  EdgeKind,
  GraphScene,
  SceneEdge,
  SceneLevel,
  SceneNode,
} from "@tessera/protocol";
// Install Pixi's no-eval polyfills before the renderer: the webview CSP forbids eval.
import "pixi.js/unsafe-eval";
import { Application, Container, Graphics, Text, Texture, TilingSprite } from "pixi.js";

import {
  aggregateOpacity,
  aggregateWidth,
  architectureMeta,
  cullBaseWire,
  linkedContainerMap,
  PARALLEL_SPACING_PX,
  parallelOffset,
  ribbonPoints,
  type ScreenView,
} from "./aggregates.js";
import {
  cameraFromState,
  clampZoom,
  fitCamera,
  screenToWorld,
  zoomAt,
  type Camera,
} from "./camera.js";
import {
  CODE_GUTTER_GAP_WORLD,
  CODE_PADDING_X_WORLD,
  CODE_PADDING_Y_WORLD,
  CODE_TITLE_ROW_WORLD,
  codeFontPx,
  codeLineHeightPx,
  codeLinesVisible,
  gutterWidthWorld,
} from "./code.js";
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

/** Clips a code line to the card width without adding an ellipsis. */
function clipText(label: Text, full: string, maxWidth: number): void {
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
  const glyphs = Array.from(full);
  let low = 0;
  let high = glyphs.length;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    label.text = glyphs.slice(0, mid).join("");
    if (label.width <= maxWidth) {
      low = mid;
    } else {
      high = mid - 1;
    }
  }
  label.text = low > 0 ? glyphs.slice(0, low).join("") : "";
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

function drawRibbon(
  graphics: Graphics,
  points: number[][],
  color: number,
  alpha: number,
  width: number,
): void {
  const curve = curveOf(points);
  const segments = 32;
  const sampled: number[][] = [];
  for (let index = 0; index <= segments; index += 1) {
    const point = curve.point(index / segments);
    sampled.push([point.x, point.y]);
  }
  graphics.moveTo(sampled[0][0], sampled[0][1]);
  for (const [x, y] of sampled.slice(1)) {
    graphics.lineTo(x, y);
  }
  graphics.stroke({ color, alpha, width, cap: "round", join: "round" });
}

/** Arrowhead with its tip on the target container boundary (curve t = 1). */
function drawRibbonArrow(
  graphics: Graphics,
  points: number[][],
  color: number,
  alpha: number,
  size: number,
): void {
  const curve = curveOf(points);
  const tip = curve.point(1);
  const tangent = curve.tangent(1);
  let length = Math.hypot(tangent.x, tangent.y);
  let ux = 1;
  let uy = 0;
  if (length > 1e-6) {
    ux = tangent.x / length;
    uy = tangent.y / length;
  } else {
    const start = curve.point(0);
    const dx = tip.x - start.x;
    const dy = tip.y - start.y;
    length = Math.hypot(dx, dy);
    if (length > 1e-6) {
      ux = dx / length;
      uy = dy / length;
    }
  }
  const backX = tip.x - ux * size;
  const backY = tip.y - uy * size;
  const half = size * 0.45;
  graphics.moveTo(tip.x, tip.y);
  graphics.lineTo(backX - uy * half, backY + ux * half);
  graphics.lineTo(backX + uy * half, backY + ux * half);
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
  const pillBackground = colorOf(cssVar("--tessera-bg-elevated", "#252526"), 0x252526);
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
  const aggregateLabelBg = new Graphics();
  app.stage.addChild(aggregateLabelBg);

  const containerGraphics = new Graphics();
  const edgeGraphics = new Graphics();
  const leafGraphics = new Graphics();
  world.addChild(containerGraphics, edgeGraphics, leafGraphics);

  const labelLayer = new Container();
  app.stage.addChild(labelLayer);
  const aggregateLabelLayer = new Container();
  app.stage.addChild(aggregateLabelLayer);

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
  const aggregates = scene.aggregates ?? [];
  const linkedContainers = linkedContainerMap(aggregates);
  const aggregateKinds = new Map<string, EdgeKind[]>();
  for (const aggregate of aggregates) {
    const key = `${aggregate.from}\u0000${aggregate.to}`;
    const kinds = aggregateKinds.get(key);
    if (!kinds) {
      aggregateKinds.set(key, [aggregate.kind]);
    } else if (!kinds.includes(aggregate.kind)) {
      kinds.push(aggregate.kind);
    }
  }

  const geometryForAggregate = (
    aggregate: AggregateEdge,
    zoom: number,
  ): { points: number[][]; source: SceneNode } | null => {
    const source = byId.get(aggregate.from);
    const target = byId.get(aggregate.to);
    if (!source || !target) {
      return null;
    }
    const kinds =
      aggregateKinds.get(`${aggregate.from}\u0000${aggregate.to}`) ?? [aggregate.kind];
    const offsetPx = parallelOffset(aggregate.kind, kinds, PARALLEL_SPACING_PX);
    return { points: ribbonPoints(source, target, offsetPx / zoom), source };
  };

  interface LabelEntry {
    node: SceneNode;
    text: Text;
    count: Text | null;
    meta: Text | null;
    metaFull: string | null;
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
    let metaFull: string | null = null;
    if (scene.level === "architecture" && node.fileCount !== undefined && node.fileCount !== null) {
      metaFull = architectureMeta(node, linkedContainers);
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
      metaFull,
      full: `${style.glyph} ${node.name}`,
      font: 0,
    });
  }

  interface AggregateLabelEntry {
    aggregate: AggregateEdge;
    text: Text;
  }
  const aggregateLabels: AggregateLabelEntry[] = [];
  if (scene.level === "architecture") {
    for (const aggregate of aggregates) {
      const text = new Text({
        text: String(aggregate.count),
        resolution: Math.min(window.devicePixelRatio || 1, 2),
        anchor: { x: 0.5, y: 0.5 },
        style: {
          fontFamily: mono,
          fontSize: 10,
          fontWeight: "600",
          fill: foreground,
          lineHeight: 12,
        },
      });
      aggregateLabelLayer.addChild(text);
      aggregateLabels.push({ aggregate, text });
    }
  }

  interface CodeEntry {
    node: SceneNode;
    gutter: Text[];
    code: Text[];
    font: number;
    lineHeight: number;
    zoom: number;
    visible: boolean;
  }
  const codeEntries: CodeEntry[] = [];
  if (scene.level === "code") {
    const resolution = Math.min(window.devicePixelRatio || 1, 2);
    for (const node of ordered) {
      const lines = node.codeLines ?? [];
      if (lines.length === 0) {
        continue;
      }
      const gutter: Text[] = [];
      const code: Text[] = [];
      const startLine = node.codeStartLine ?? 1;
      for (let index = 0; index < lines.length; index += 1) {
        const gutterText = new Text({
          text: String(startLine + index),
          resolution,
          anchor: { x: 1, y: 0 },
          style: {
            fontFamily: mono,
            fontSize: 9,
            fontWeight: "400",
            fill: muted,
            lineHeight: 10,
          },
        });
        gutterText.visible = false;
        labelLayer.addChild(gutterText);
        gutter.push(gutterText);
        const codeText = new Text({
          text: "",
          resolution,
          anchor: { x: 0, y: 0 },
          style: {
            fontFamily: mono,
            fontSize: 9,
            fontWeight: "400",
            fill: foreground,
            lineHeight: 10,
          },
        });
        codeText.visible = false;
        labelLayer.addChild(codeText);
        code.push(codeText);
      }
      codeEntries.push({
        node,
        gutter,
        code,
        font: 0,
        lineHeight: 0,
        zoom: 0,
        visible: false,
      });
    }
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

  const drawNodes = (zoom: number): void => {
    containerGraphics.clear();
    leafGraphics.clear();
    for (const node of ordered) {
      drawNode(
        parents.has(node.id) ? containerGraphics : leafGraphics,
        node,
        zoom,
        scene.level,
      );
    }
  };

  const initial = options.initialCamera;
  let camera: Camera = initial
    ? cameraFromState(initial, { width: app.screen.width, height: app.screen.height })
    : fitCamera(scene.extent, { width: app.screen.width, height: app.screen.height }, 40);
  let drawnZoom = -1;
  let drawnEdgesKey = "";
  let lastCameraKey = "";

  const drawEdges = (zoom: number): void => {
    edgeGraphics.clear();
    if (aggregates.length > 0) {
      for (const aggregate of aggregates) {
        const geometry = geometryForAggregate(aggregate, zoom);
        if (!geometry) {
          continue;
        }
        const widthPx = aggregateWidth(aggregate.count);
        const alpha = theme === "hc" ? 1 : aggregateOpacity(aggregate.count);
        const color = theme === "hc" ? 0xffffff : hueColor(geometry.source.kind, theme);
        const width = (theme === "hc" ? Math.max(2, widthPx) : widthPx) / zoom;
        drawRibbon(edgeGraphics, geometry.points, color, alpha, width);
        drawRibbonArrow(
          edgeGraphics,
          geometry.points,
          color,
          theme === "hc" ? 1 : Math.min(1, alpha + 0.2),
          Math.max(7, widthPx * 1.2) / zoom,
        );
      }
      return;
    }

    const view: ScreenView = {
      x: camera.x,
      y: camera.y,
      zoom,
      width: app.screen.width,
      height: app.screen.height,
    };
    for (const edge of scene.edges) {
      const source = byId.get(edge.from);
      const target = byId.get(edge.to);
      if (!source || !target || edge.points.length < 2) {
        continue;
      }
      const culling = cullBaseWire(edge.points, source, target, view);
      if (!culling.visible) {
        continue;
      }
      const style = EDGE_STYLE[edge.confidence];
      const color = theme === "hc" ? 0xffffff : hueColor(source.kind, theme);
      const alpha = (theme === "hc" ? 1 : style.alpha) * culling.opacity;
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
      if (meta && entry.metaFull !== null) {
        meta.visible = true;
        fitText(meta, entry.metaFull, node.w * zoom - PAD * 2);
        meta.position.set(left + PAD, top + header * 0.38);
      }
    }
  };

  const updateAggregateLabels = (): void => {
    aggregateLabelBg.clear();
    if (aggregateLabels.length === 0) {
      return;
    }
    const width = app.screen.width;
    const height = app.screen.height;
    if (width <= 0 || height <= 0) {
      for (const entry of aggregateLabels) {
        entry.text.visible = false;
      }
      return;
    }
    const placed: { x: number; y: number; w: number; h: number }[] = [];
    const candidates: readonly [number, number][] = [
      [0, 0],
      [0, -14],
      [0, 14],
      [0, -28],
      [0, 28],
      [-24, 0],
      [24, 0],
      [-24, -14],
      [24, 14],
    ];
    for (const entry of aggregateLabels) {
      entry.text.visible = false;
      const geometry = geometryForAggregate(entry.aggregate, camera.zoom);
      if (!geometry) {
        continue;
      }
      const curve = curveOf(geometry.points);
      const mid = curve.point(0.5);
      const sx = mid.x * camera.zoom + camera.x;
      const sy = mid.y * camera.zoom + camera.y;
      if (
        !Number.isFinite(sx) ||
        !Number.isFinite(sy) ||
        sx < 0 ||
        sx > width ||
        sy < 0 ||
        sy > height
      ) {
        continue;
      }
      entry.text.text = String(entry.aggregate.count);
      const labelWidth = entry.text.width + 8;
      const labelHeight = entry.text.height + 4;
      for (const [dx, dy] of candidates) {
        const x = sx + dx;
        const y = sy + dy;
        const candidate = {
          x: x - labelWidth / 2,
          y: y - labelHeight / 2,
          w: labelWidth,
          h: labelHeight,
        };
        if (
          candidate.x < 2 ||
          candidate.y < 2 ||
          candidate.x + candidate.w > width - 2 ||
          candidate.y + candidate.h > height - 2
        ) {
          continue;
        }
        if (
          placed.some(
            (rect) =>
              !(
                candidate.x + candidate.w + 2 <= rect.x ||
                rect.x + rect.w + 2 <= candidate.x ||
                candidate.y + candidate.h + 2 <= rect.y ||
                rect.y + rect.h + 2 <= candidate.y
              ),
          )
        ) {
          continue;
        }
        placed.push(candidate);
        entry.text.position.set(x, y);
        entry.text.visible = true;
        aggregateLabelBg
          .roundRect(candidate.x, candidate.y, candidate.w, candidate.h, 4)
          .fill({ color: pillBackground, alpha: theme === "hc" ? 1 : 0.9 })
          .stroke({ color: theme === "hc" ? 0xffffff : foreground, width: 1, alpha: 0.35 });
        break;
      }
    }
  };

  const updateCodeLabels = (): void => {
    if (codeEntries.length === 0) {
      return;
    }
    const zoom = camera.zoom;
    const width = app.screen.width;
    const height = app.screen.height;
    const font = codeFontPx(zoom);
    const lineHeight = codeLineHeightPx(zoom);
    const showCode = codeLinesVisible(zoom) && width > 0 && height > 0;
    for (const entry of codeEntries) {
      const { node } = entry;
      const left = node.x * zoom + camera.x;
      const top = node.y * zoom + camera.y;
      const right = left + node.w * zoom;
      const bottom = top + node.h * zoom;
      const onScreen = right > 0 && left < width && bottom > 0 && top < height;
      const visible = showCode && onScreen;
      if (!visible) {
        if (entry.visible) {
          for (const text of entry.gutter) {
            text.visible = false;
          }
          for (const text of entry.code) {
            text.visible = false;
          }
          entry.visible = false;
        }
        continue;
      }
      entry.visible = true;
      const metricsChanged = entry.font !== font || entry.lineHeight !== lineHeight;
      const zoomChanged = entry.zoom !== zoom;
      if (metricsChanged) {
        entry.font = font;
        entry.lineHeight = lineHeight;
        for (const text of entry.gutter) {
          text.style.fontSize = font;
          text.style.lineHeight = lineHeight;
        }
        for (const text of entry.code) {
          text.style.fontSize = font;
          text.style.lineHeight = lineHeight;
        }
      }
      if (zoomChanged) {
        entry.zoom = zoom;
      }
      const lines = node.codeLines ?? [];
      const startLine = node.codeStartLine ?? 1;
      const padding = CODE_PADDING_X_WORLD * zoom;
      const gutterWidth = gutterWidthWorld(startLine, lines.length) * zoom;
      const gap = CODE_GUTTER_GAP_WORLD * zoom;
      const gutterRight = left + padding + gutterWidth;
      const codeLeft = gutterRight + gap;
      const maxCodeWidth = right - padding - codeLeft;
      const firstY = top + (CODE_TITLE_ROW_WORLD + CODE_PADDING_Y_WORLD) * zoom;
      const updateText = zoomChanged || metricsChanged;
      for (let index = 0; index < entry.code.length; index += 1) {
        const y = firstY + index * lineHeight;
        const gutterText = entry.gutter[index];
        gutterText.visible = true;
        gutterText.position.set(gutterRight, y);
        const codeText = entry.code[index];
        codeText.visible = true;
        codeText.position.set(codeLeft, y);
        if (updateText) {
          clipText(codeText, lines[index] ?? "", maxCodeWidth);
        }
      }
    }
  };

  const render = (): void => {
    if (Math.abs(camera.zoom - drawnZoom) > 1e-9) {
      drawNodes(camera.zoom);
      drawnZoom = camera.zoom;
    }
    world.position.set(camera.x, camera.y);
    world.scale.set(camera.zoom);
    grid.tilePosition.set(camera.x, camera.y);
    const edgesKey = `${camera.x},${camera.y},${camera.zoom},${app.screen.width},${app.screen.height}`;
    if (edgesKey !== drawnEdgesKey) {
      drawEdges(camera.zoom);
      drawnEdgesKey = edgesKey;
    }
    updateLabels();
    updateAggregateLabels();
    updateCodeLabels();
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
