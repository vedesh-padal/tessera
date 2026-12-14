import assert from "node:assert/strict";
import { test } from "node:test";

import {
  parseIndexProgress,
  parseIndexReady,
  progressStatus,
  readyStatus,
} from "./index.js";

test("index progress validates fields and keeps the optional message", () => {
  const value = {
    jobId: "idx_1",
    stage: "parse",
    current: 1,
    total: 2,
    message: "parsed src/lib.rs",
  };
  assert.deepEqual(parseIndexProgress(value), value);
  assert.equal(parseIndexProgress({ ...value, stage: "bogus" }), null);
  assert.equal(parseIndexProgress({ ...value, current: "1" }), null);
  assert.equal(parseIndexProgress(null), null);
  assert.deepEqual(progressStatus(parseIndexProgress({ ...value, total: 0 })!), {
    text: "$(sync~spin) Tessera: parse",
    tooltip: "parsed src/lib.rs",
  });
});

test("index ready validates stats and formats the status summary", () => {
  const ready = {
    revision: 1,
    cached: false,
    stats: {
      files: 2,
      nodes: 36,
      edges: 69,
      byKind: { function: 9 },
      unresolved: 0,
      parseErrors: 0,
      indexMs: 4,
    },
  };
  assert.deepEqual(parseIndexReady(ready), ready);
  assert.equal(parseIndexReady({ ...ready, stats: { files: 2 } }), null);
  assert.equal(parseIndexReady({ ...ready, cached: "no" }), null);
  assert.deepEqual(readyStatus(parseIndexReady(ready)!), {
    text: "$(check) Tessera: 36 nodes / 69 edges",
    tooltip: "Revision 1, 2 files, 4 ms",
  });
});
