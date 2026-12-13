import assert from "node:assert/strict";
import { PassThrough } from "node:stream";
import { test } from "node:test";

import {
  EngineClient,
  EngineError,
  PROTOCOL_VERSION,
  type InitializeParams,
  type InitializeResult,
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

function harness(t: { after(fn: () => void): void }): {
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
    client: new EngineClient({ readable: toClient, writable: toEngine }),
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
