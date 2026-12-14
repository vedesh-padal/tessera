import type { IndexProgress, IndexReady, IndexStage } from "@tessera/protocol";

const STAGES: ReadonlySet<string> = new Set([
  "discover",
  "parse",
  "resolve",
  "enrich",
  "layout",
  "persist",
]);

export interface StatusCopy {
  text: string;
  tooltip: string;
}

/** Validates an `index/progress` notification payload. */
export function parseIndexProgress(value: unknown): IndexProgress | null {
  if (!value || typeof value !== "object") {
    return null;
  }
  const progress = value as Record<string, unknown>;
  if (
    typeof progress.jobId !== "string" ||
    typeof progress.stage !== "string" ||
    !STAGES.has(progress.stage) ||
    typeof progress.current !== "number" ||
    typeof progress.total !== "number"
  ) {
    return null;
  }
  if (
    progress.message !== undefined &&
    progress.message !== null &&
    typeof progress.message !== "string"
  ) {
    return null;
  }
  return {
    jobId: progress.jobId,
    stage: progress.stage as IndexStage,
    current: progress.current,
    total: progress.total,
    ...(typeof progress.message === "string" ? { message: progress.message } : {}),
  };
}

/** Validates an `index/ready` notification payload. */
export function parseIndexReady(value: unknown): IndexReady | null {
  if (!value || typeof value !== "object") {
    return null;
  }
  const ready = value as Record<string, unknown>;
  const stats = ready.stats;
  if (
    typeof ready.revision !== "number" ||
    typeof ready.cached !== "boolean" ||
    !stats ||
    typeof stats !== "object"
  ) {
    return null;
  }
  const counts = stats as Record<string, unknown>;
  if (
    typeof counts.files !== "number" ||
    typeof counts.nodes !== "number" ||
    typeof counts.edges !== "number" ||
    typeof counts.unresolved !== "number" ||
    typeof counts.parseErrors !== "number" ||
    typeof counts.indexMs !== "number" ||
    !counts.byKind ||
    typeof counts.byKind !== "object"
  ) {
    return null;
  }
  return {
    revision: ready.revision,
    cached: ready.cached,
    stats: {
      files: counts.files,
      nodes: counts.nodes,
      edges: counts.edges,
      byKind: counts.byKind as Record<string, number>,
      unresolved: counts.unresolved,
      parseErrors: counts.parseErrors,
      indexMs: counts.indexMs,
    },
  };
}

/** Status bar copy while an index job is running. */
export function progressStatus(progress: IndexProgress): StatusCopy {
  const counts = progress.total > 0 ? ` ${progress.current}/${progress.total}` : "";
  return {
    text: `$(sync~spin) Tessera: ${progress.stage}${counts}`,
    tooltip: progress.message ?? `Indexing: ${progress.stage}${counts}`,
  };
}

/** Status bar copy once `index/ready` arrives. */
export function readyStatus(ready: IndexReady): StatusCopy {
  return {
    text: `$(check) Tessera: ${ready.stats.nodes} nodes / ${ready.stats.edges} edges`,
    tooltip: `Revision ${ready.revision}, ${ready.stats.files} files, ${ready.stats.indexMs} ms`,
  };
}
