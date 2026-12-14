import assert from "node:assert/strict";
import { PassThrough } from "node:stream";
import { test } from "node:test";

import {
  EngineClient,
  EngineError,
  PROTOCOL_VERSION,
  type GraphScene,
  type InitializeParams,
  type InitializeResult,
  type SceneRequest,
} from "./client.js";

function frame(value: unknown): Buffer {
  const body = Buffer.from(JSON.stringify(value), "utf8");
  return Buffer.concat([Buffer.from(`Content-Length: ${body.length}\r\n\r\n`, "ascii"), body]);
}

/** Reads frames from the engine side of the fake duplex, buffering any that arrive early. */
class FrameReader {
  private buffer: Buffer = Buffer.alloc(0);
  private readonly frames: string[] = [];
  private waiting: ((frame: string) => void) | null = null;

  constructor(stream: PassThrough) {
    stream.on("data", (chunk: Buffer) => this.receive(chunk));
  }

  next(): Promise<string> {
    const buffered = this.frames.shift();
    if (buffered !== undefined) {
      return Promise.resolve(buffered);
    }
    return new Promise((resolve) => {
      this.waiting = resolve;
    });
  }

  private receive(chunk: Buffer): void {
    this.buffer = Buffer.concat([this.buffer, chunk]);
    for (;;) {
      const headerEnd = this.buffer.indexOf("\r\n\r\n");
      if (headerEnd < 0) {
        return;
      }
      const header = this.buffer.subarray(0, headerEnd).toString("ascii");
      const match = /content-length:\s*(\d+)/i.exec(header);
      assert.ok(match, "the client wrote a Content-Length header");
      const length = Number(match[1]);
      if (this.buffer.length < headerEnd + 4 + length) {
        return;
      }
      const body = this.buffer.subarray(headerEnd + 4, headerEnd + 4 + length).toString("utf8");
      this.buffer = this.buffer.subarray(headerEnd + 4 + length);

      const resolve = this.waiting;
      if (resolve) {
        this.waiting = null;
        resolve(body);
      } else {
        this.frames.push(body);
      }
    }
  }
}

function harness(
  t: { after(fn: () => void): void },
  timeoutMs?: number,
): {
  client: EngineClient;
  reader: FrameReader;
  toClient: PassThrough;
} {
  const toEngine = new PassThrough();
  const toClient = new PassThrough();
  t.after(() => {
    toEngine.end();
    toClient.end();
  });
  return {
    client: new EngineClient({ readable: toClient, writable: toEngine }, timeoutMs),
    reader: new FrameReader(toEngine),
    toClient,
  };
}

const params: InitializeParams = {
  protocolVersion: PROTOCOL_VERSION,
  clientInfo: { name: "client-test", version: "0.0.0" },
  workspaceFolders: [],
  capabilities: { webview: false, lm: false, git: false },
  settings: {},
};

test("initialize sends protocol version 1 and resolves with the engine result", async (t) => {
  const { client, reader, toClient } = harness(t);

  const reply = client.initialize(params);
  const request = JSON.parse(await reader.next()) as {
    id: number;
    method: string;
    params: { protocolVersion: number };
  };
  assert.equal(request.method, "initialize");
  assert.equal(request.params.protocolVersion, PROTOCOL_VERSION);

  const result: InitializeResult = {
    protocolVersion: PROTOCOL_VERSION,
    engineVersion: "0.0.0",
    capabilities: [],
    languages: [],
    cache: { state: "cold", revision: null },
  };
  toClient.write(frame({ jsonrpc: "2.0", id: request.id, result }));

  assert.deepEqual(await reply, result);
});

test("scene sends layout/scene with the Module request", async (t) => {
  const { client, reader, toClient } = harness(t);
  const request: SceneRequest = {
    canvasId: "canvas_root",
    camera: {
      x: 0,
      y: 0,
      zoom: 1,
      viewport: { width: 800, height: 600 },
      dpr: 1,
    },
    level: "module",
    filters: {
      kinds: null,
      edgeKinds: [],
      visibility: "all",
      languages: [],
      tests: true,
      external: true,
      diff: "all",
      heatmap: "none",
    },
    margin: 200,
  };
  const scene: GraphScene = {
    apiVersion: 1,
    canvasId: "canvas_root",
    level: "module",
    camera: request.camera!,
    nodes: [],
    edges: [],
    aggregates: [],
    boundaries: [],
    extent: { x: 0, y: 0, w: 0, h: 0 },
    revision: 1,
  };

  const reply = client.scene(request);
  const sent = JSON.parse(await reader.next()) as {
    id: number;
    method: string;
    params: SceneRequest;
  };
  assert.equal(sent.method, "layout/scene");
  assert.deepEqual(sent.params, request);

  toClient.write(frame({ jsonrpc: "2.0", id: sent.id, result: scene }));
  assert.deepEqual(await reply, scene);
});

test("a JSON-RPC error rejects with the engine code", async (t) => {
  const { client, reader, toClient } = harness(t);

  const reply = client.health();
  const request = JSON.parse(await reader.next()) as { id: number };
  toClient.write(
    frame({
      jsonrpc: "2.0",
      id: request.id,
      error: { code: -32002, message: "initialize before any other request" },
    }),
  );

  await assert.rejects(reply, (error: unknown) => {
    assert.ok(error instanceof EngineError);
    assert.equal(error.code, -32002);
    return true;
  });
});

test("a reply split across chunks resolves, and two replies in one chunk are matched by id", async (t) => {
  const { client, reader, toClient } = harness(t);

  const first = client.health();
  const second = client.health();
  const requestA = JSON.parse(await reader.next()) as { id: number };
  const requestB = JSON.parse(await reader.next()) as { id: number };
  assert.notEqual(requestA.id, requestB.id);

  const firstReply = frame({ jsonrpc: "2.0", id: requestA.id, result: { status: "ok" } });
  toClient.write(firstReply.subarray(0, 7));
  toClient.write(firstReply.subarray(7));
  toClient.write(frame({ jsonrpc: "2.0", id: requestB.id, result: { status: "degraded" } }));

  assert.deepEqual(await first, { status: "ok" });
  assert.deepEqual(await second, { status: "degraded" });
});

test("a request with no reply rejects inside the timeout window", async (t) => {
  const { client } = harness(t, 20);

  const started = Date.now();
  await assert.rejects(client.health(), (error: unknown) => {
    assert.ok(error instanceof EngineError);
    assert.equal(error.code, -32003);
    assert.match(error.message, /timed out after 20 ms/);
    return true;
  });
  assert.ok(Date.now() - started < 2_000, "the timeout fires instead of hanging");
});

test("a reply larger than 64 MB is refused instead of buffered", async (t) => {
  const { client, reader, toClient } = harness(t);

  const reply = client.health();
  const request = JSON.parse(await reader.next()) as { id: number };
  const oversized = 64 * 1024 * 1024 + 1;
  toClient.write(Buffer.from(`Content-Length: ${oversized}\r\n\r\n`, "ascii"));

  await assert.rejects(reply, (error: unknown) => {
    assert.ok(error instanceof EngineError);
    assert.equal(error.code, -32007);
    return true;
  });
});

test("initialized is a notification with no id", async (t) => {
  const { client, reader } = harness(t);

  client.initialized();
  const notification = JSON.parse(await reader.next()) as { id?: number; method: string };

  assert.equal(notification.method, "initialized");
  assert.equal(notification.id, undefined);
});

test("indexStart sends index/start with a mode and resolves the job id", async (t) => {
  const { client, reader, toClient } = harness(t);

  const reply = client.indexStart("auto");
  const sent = JSON.parse(await reader.next()) as {
    id: number;
    method: string;
    params: { mode: string };
  };
  assert.equal(sent.method, "index/start");
  assert.deepEqual(sent.params, { mode: "auto" });

  toClient.write(frame({ jsonrpc: "2.0", id: sent.id, result: { jobId: "idx_1" } }));
  assert.deepEqual(await reply, { jobId: "idx_1" });
});

test("notifications reach the handler without consuming pending replies", async (t) => {
  const { client, reader, toClient } = harness(t);
  const seen: { method: string; params: unknown }[] = [];
  const unsubscribe = client.onNotification((method, params) => seen.push({ method, params }));

  const health = client.health();
  const sent = JSON.parse(await reader.next()) as { id: number };

  const progress = {
    jobId: "idx_1",
    stage: "discover",
    current: 2,
    total: 3,
    message: "walking workspace",
  };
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
  toClient.write(frame({ jsonrpc: "2.0", method: "index/progress", params: progress }));
  toClient.write(frame({ jsonrpc: "2.0", method: "index/ready", params: ready }));
  toClient.write(frame({ jsonrpc: "2.0", id: sent.id, result: { status: "ok" } }));

  assert.deepEqual(await health, { status: "ok" });
  assert.deepEqual(seen, [
    { method: "index/progress", params: progress },
    { method: "index/ready", params: ready },
  ]);

  unsubscribe();
  toClient.write(frame({ jsonrpc: "2.0", method: "index/progress", params: progress }));
  await new Promise((resolve) => setTimeout(resolve, 10));
  assert.equal(seen.length, 2, "unsubscribe stops delivery");
});
