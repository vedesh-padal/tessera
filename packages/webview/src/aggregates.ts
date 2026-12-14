import type { AggregateEdge, EdgeKind, SceneNode } from "@tessera/protocol";

/** Screen-space spacing between parallel ribbon kinds on one container pair. */
export const PARALLEL_SPACING_PX = 6;
/** Base wires shorter than this on screen are dropped (`04 §6.4`). */
export const WIRE_MIN_SPAN_PX = 6;
/** Base wires fade in linearly from WIRE_MIN_SPAN_PX to this span. */
export const WIRE_FADE_SPAN_PX = 12;

export interface RectLike {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface ScreenView {
  /** World-to-screen translation (camera.x/camera.y in the renderer). */
  x: number;
  y: number;
  zoom: number;
  width: number;
  height: number;
}

export interface Point {
  x: number;
  y: number;
}

function clamp(value: number, minimum: number, maximum: number): number {
  return Math.min(maximum, Math.max(minimum, value));
}

/** `04 §7.2` ribbon width in screen pixels. */
export function aggregateWidth(count: number): number {
  const safe = Math.max(0, count);
  return clamp(1 + Math.log2(1 + safe) * 1.5, 1, 14);
}

/** `04 §7.2` ribbon opacity; HC styling is applied by the renderer. */
export function aggregateOpacity(count: number): number {
  const safe = Math.max(0, count);
  return clamp(0.15 + safe / 200, 0.15, 0.6);
}

const AGGREGATE_KIND_ORDER: readonly EdgeKind[] = [
  "calls",
  "references",
  "imports",
  "re_exports",
];

function kindRank(kind: EdgeKind): number {
  const index = AGGREGATE_KIND_ORDER.indexOf(kind);
  return index < 0 ? AGGREGATE_KIND_ORDER.length : index;
}

/**
 * Deterministic parallel offset in screen pixels for one kind on a pair with
 * one or more kinds. Kinds are sorted by the aggregate order, centered on 0.
 */
export function parallelOffset(
  kind: EdgeKind,
  kinds: readonly EdgeKind[],
  spacing = PARALLEL_SPACING_PX,
): number {
  const unique = [...new Set(kinds)].sort(
    (left, right) => kindRank(left) - kindRank(right) || left.localeCompare(right),
  );
  const index = unique.indexOf(kind);
  if (index < 0 || unique.length <= 1) {
    return 0;
  }
  return (index - (unique.length - 1) / 2) * spacing;
}

function center(rect: RectLike): Point {
  return { x: rect.x + rect.w / 2, y: rect.y + rect.h / 2 };
}

/** Where the ray from the rect centre toward `toward` leaves the rect. */
export function boundaryPoint(rect: RectLike, toward: Point): Point {
  const origin = center(rect);
  const dx = toward.x - origin.x;
  const dy = toward.y - origin.y;
  const tx = Math.abs(dx) > Number.EPSILON ? rect.w / 2 / Math.abs(dx) : Number.POSITIVE_INFINITY;
  const ty = Math.abs(dy) > Number.EPSILON ? rect.h / 2 / Math.abs(dy) : Number.POSITIVE_INFINITY;
  const t = Math.min(tx, ty, 1);
  return { x: origin.x + dx * t, y: origin.y + dy * t };
}

/**
 * Cubic Bézier from the source boundary to the target boundary with a
 * perpendicular bend clamped to 24..160 world units plus a parallel offset for
 * multiple kinds on the same pair.
 */
export function ribbonPoints(
  from: RectLike,
  to: RectLike,
  offsetWorld = 0,
): [number, number][] {
  const fromCenter = center(from);
  const toCenter = center(to);
  const start = boundaryPoint(from, toCenter);
  const end = boundaryPoint(to, fromCenter);
  const dx = end.x - start.x;
  const dy = end.y - start.y;
  const distance = Math.max(1, Math.hypot(dx, dy));
  const bend = clamp(distance * 0.18, 24, 160) + offsetWorld;
  const nx = -dy / distance;
  const ny = dx / distance;
  const control = (t: number): [number, number] => [
    start.x + dx * t + nx * bend,
    start.y + dy * t + ny * bend,
  ];
  return [
    [start.x, start.y],
    control(0.33),
    control(0.66),
    [end.x, end.y],
  ];
}

function rectVisible(rect: RectLike, view: ScreenView): boolean {
  const left = rect.x * view.zoom + view.x;
  const top = rect.y * view.zoom + view.y;
  const right = (rect.x + rect.w) * view.zoom + view.x;
  const bottom = (rect.y + rect.h) * view.zoom + view.y;
  return right > 0 && left < view.width && bottom > 0 && top < view.height;
}

function pointVisible(point: Point, view: ScreenView): boolean {
  return point.x >= 0 && point.x <= view.width && point.y >= 0 && point.y <= view.height;
}

/** Fades base wires from 6 px (dropped) to 12 px (full opacity). */
export function baseWireSpanOpacity(spanPx: number): number {
  if (spanPx <= WIRE_MIN_SPAN_PX) {
    return 0;
  }
  if (spanPx >= WIRE_FADE_SPAN_PX) {
    return 1;
  }
  return (spanPx - WIRE_MIN_SPAN_PX) / (WIRE_FADE_SPAN_PX - WIRE_MIN_SPAN_PX);
}

export interface WireCulling {
  visible: boolean;
  /** Multiplier applied to the base wire's confidence alpha. */
  opacity: number;
}

/**
 * Module/Code culling: drop wires whose both endpoint rects are offscreen,
 * and fade/drop wires whose endpoint screen distance is below the tiny-span
 * threshold (`04 §6.4`).
 */
export function cullBaseWire(
  points: readonly (readonly [number, number])[],
  from: RectLike | undefined,
  to: RectLike | undefined,
  view: ScreenView,
): WireCulling {
  if (points.length < 2 || view.width <= 0 || view.height <= 0) {
    return { visible: false, opacity: 0 };
  }
  const first = points[0];
  const last = points[points.length - 1];
  const start: Point = { x: first[0] * view.zoom + view.x, y: first[1] * view.zoom + view.y };
  const end: Point = { x: last[0] * view.zoom + view.x, y: last[1] * view.zoom + view.y };
  const fromVisible = from ? rectVisible(from, view) : pointVisible(start, view);
  const toVisible = to ? rectVisible(to, view) : pointVisible(end, view);
  if (!fromVisible && !toVisible) {
    return { visible: false, opacity: 0 };
  }
  const span = Math.hypot(end.x - start.x, end.y - start.y);
  const opacity = baseWireSpanOpacity(span);
  return { visible: opacity > 0, opacity };
}

/** Distinct linked containers from aggregates, in both directions. */
export function linkedContainerMap(
  aggregates: readonly AggregateEdge[],
): Map<string, Set<string>> {
  const linked = new Map<string, Set<string>>();
  const add = (from: string, to: string): void => {
    if (from === to) {
      return;
    }
    let peers = linked.get(from);
    if (!peers) {
      peers = new Set<string>();
      linked.set(from, peers);
    }
    peers.add(to);
  };
  for (const aggregate of aggregates) {
    add(aggregate.from, aggregate.to);
    add(aggregate.to, aggregate.from);
  }
  return linked;
}

export function countLabel(count: number, singular: string, plural: string): string {
  return `${count} ${count === 1 ? singular : plural}`;
}

export function architectureFileLabel(count: number): string {
  return countLabel(count, "file", "files");
}

export function architectureDepLabel(count: number): string {
  return countLabel(count, "dep", "deps");
}

/**
 * Architecture card meta line: crate cards show distinct linked crates from
 * aggregates; workspace/directory cards never claim dependency counts.
 */
export function architectureMeta(
  node: Pick<SceneNode, "id" | "kind" | "fileCount">,
  linked: ReadonlyMap<string, ReadonlySet<string>>,
): string {
  const files = architectureFileLabel(node.fileCount ?? 0);
  if (node.kind !== "crate") {
    return files;
  }
  const deps = linked.get(node.id)?.size ?? 0;
  return `${files} · ${architectureDepLabel(deps)}`;
}
