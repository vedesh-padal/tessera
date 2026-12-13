import type { Readable, Writable } from "node:stream";

/** The only version this client speaks; the engine refuses anything else. */
export const PROTOCOL_VERSION = 1 as const;

/** Per-request timeout from `06 §8`; a request with no reply is cancelled locally. */
export const DEFAULT_TIMEOUT_MS = 30_000;

/** Matches `tess-protocol`'s cap so neither side accepts a larger frame. */
const MAX_FRAME_BYTES = 64 * 1024 * 1024;

export interface ClientInfo {
  name: string;
  version: string;
}

export interface WorkspaceFolder {
  name: string;
  uri: string;
}

/** `initialize` params, hand-written from `03 §9.4` until TASK-024 generates them. */
export interface InitializeParams {
  protocolVersion: typeof PROTOCOL_VERSION;
  clientInfo: ClientInfo;
  workspaceFolders: WorkspaceFolder[];
  capabilities: { webview: boolean; lm: boolean; git: boolean };
  settings: Record<string, unknown>;
  auth?: string;
}

export interface InitializeResult {
  protocolVersion: number;
  engineVersion: string;
  capabilities: string[];
  languages: string[];
  cache: { state: string; revision: number | null };
}

/** `memory` is in bytes, `uptime` in milliseconds, `revision` is null before the first index. */
export interface HealthResult {
  status: string;
  revision: number | null;
  memory: number;
  uptime: number;
}

/** `shutdown` replies with an empty object. */
export type ShutdownResult = Record<string, never>;

/** The engine connection the client drives; a child process in production, a pair of streams in tests. */
export interface Transport {
  readable: Readable;
  writable: Writable;
}

interface Pending {
  resolve: (value: unknown) => void;
  reject: (error: Error) => void;
}

interface RpcErrorBody {
  code: number;
  message: string;
  data?: unknown;
}

interface RpcReply {
  jsonrpc: string;
  id: number;
  result?: unknown;
  error?: RpcErrorBody;
}

export class EngineError extends Error {
  constructor(
    readonly code: number,
    message: string,
  ) {
    super(message);
    this.name = "EngineError";
  }
}

export class EngineClient {
  private nextId = 1;
  private readonly pending = new Map<number, Pending>();
  private buffer: Buffer = Buffer.alloc(0);
  private closed = false;

  constructor(
    private readonly transport: Transport,
    private readonly timeoutMs: number = DEFAULT_TIMEOUT_MS,
  ) {
    transport.readable.on("data", (chunk: Buffer) => this.receive(chunk));
    transport.readable.on("end", () =>
      this.failAll(new EngineError(-32002, "engine closed the stream")),
    );
    transport.readable.on("error", (error: Error) => this.failAll(error));
  }

  initialize(params: InitializeParams): Promise<InitializeResult> {
    return this.request("initialize", params);
  }

  /** `initialized` acknowledges the handshake; a notification, so no id and no reply (`06 §9`). */
  initialized(): void {
    this.write({ jsonrpc: "2.0", method: "initialized" });
  }

  health(): Promise<HealthResult> {
    return this.request("health");
  }

  shutdown(): Promise<ShutdownResult> {
    return this.request("shutdown");
  }

  /** `exit` is a notification: no id, no reply. */
  exit(): void {
    this.write({ jsonrpc: "2.0", method: "exit" });
  }

  private request<T>(method: string, params?: unknown, timeoutMs: number = this.timeoutMs): Promise<T> {
    if (this.closed) {
      return Promise.reject(new EngineError(-32002, "engine is not running"));
    }
    const id = this.nextId++;
    const message: Record<string, unknown> = { jsonrpc: "2.0", id, method };
    if (params !== undefined) {
      message.params = params;
    }
    return new Promise<T>((resolve, reject) => {
      // -32003 (Cancelled): the engine never answered, so the client gives up.
      const timer = setTimeout(() => {
        this.pending.delete(id);
        reject(new EngineError(-32003, `${method} timed out after ${timeoutMs} ms`));
      }, timeoutMs);
      timer.unref();
      this.pending.set(id, {
        resolve: (value: unknown) => {
          clearTimeout(timer);
          resolve(value as T);
        },
        reject: (error) => {
          clearTimeout(timer);
          reject(error);
        },
      });
      this.write(message);
    });
  }

  private write(message: unknown): void {
    const body = Buffer.from(JSON.stringify(message), "utf8");
    const header = Buffer.from(`Content-Length: ${body.length}\r\n\r\n`, "ascii");
    this.transport.writable.write(Buffer.concat([header, body]));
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
      if (!match) {
        this.failAll(new EngineError(-32700, "reply has no Content-Length"));
        this.buffer = Buffer.alloc(0);
        return;
      }
      const length = Number(match[1]);
      if (length > MAX_FRAME_BYTES) {
        this.failAll(new EngineError(-32007, `reply frame of ${length} bytes exceeds the 64 MB limit`));
        this.buffer = Buffer.alloc(0);
        return;
      }
      const bodyStart = headerEnd + 4;
      if (this.buffer.length < bodyStart + length) {
        return;
      }
      const body = this.buffer.subarray(bodyStart, bodyStart + length).toString("utf8");
      this.buffer = this.buffer.subarray(bodyStart + length);
      this.dispatch(body);
    }
  }

  private dispatch(body: string): void {
    let reply: RpcReply;
    try {
      reply = JSON.parse(body) as RpcReply;
    } catch {
      this.failAll(new EngineError(-32700, "reply is not JSON"));
      return;
    }
    const pending = this.pending.get(reply.id);
    if (!pending) {
      return;
    }
    this.pending.delete(reply.id);
    if (reply.error) {
      pending.reject(new EngineError(reply.error.code, reply.error.message));
    } else {
      pending.resolve(reply.result);
    }
  }

  private failAll(error: Error): void {
    this.closed = true;
    for (const pending of this.pending.values()) {
      pending.reject(error);
    }
    this.pending.clear();
  }
}
