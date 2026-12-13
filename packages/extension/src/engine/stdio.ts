import { spawn } from "node:child_process";
import type { ChildProcessWithoutNullStreams } from "node:child_process";

import { EngineClient } from "./client.js";

export interface EngineProcess {
  client: EngineClient;
  onStderr(listener: (line: string) => void): void;
  onExit(listener: (code: number | null) => void): void;
  /** `shutdown`, then `exit`, then a kill if the process is still there. */
  dispose(): Promise<void>;
}

/** Spawns the engine. Stdio is the only transport for the extension link (`06 §8`). */
export function spawnEngine(binary: string): EngineProcess {
  const child: ChildProcessWithoutNullStreams = spawn(binary, [], { stdio: "pipe" });
  const client = new EngineClient({ readable: child.stdout, writable: child.stdin });

  return {
    client,
    onStderr(listener) {
      child.stderr.setEncoding("utf8");
      child.stderr.on("data", (line: string) => listener(line.trimEnd()));
    },
    onExit(listener) {
      child.on("exit", (code) => listener(code));
    },
    async dispose() {
      try {
        await this.client.shutdown();
      } catch {
        // The engine may already be gone; `exit` and the kill below still run.
      }
      try {
        this.client.exit();
      } catch {
        // Same: a closed stdin is not an error on the way out.
      }
      child.kill();
    },
  };
}
