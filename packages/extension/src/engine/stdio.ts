import { spawn } from "node:child_process";
import type { ChildProcessWithoutNullStreams } from "node:child_process";

import { EngineClient } from "./client.js";

export interface EngineProcess {
  client: EngineClient;
  onStderr(listener: (line: string) => void): void;
  onExit(listener: (code: number | null) => void): void;
  /** Spawn failures (wrong path, not executable); surfaces instead of throwing. */
  onError(listener: (error: Error) => void): void;
  /** `shutdown`, then `exit`, then a kill if the process is still there. */
  dispose(): Promise<void>;
}

/** Spawns the engine. Stdio is the only transport for the extension link (`06 §8`). */
export function spawnEngine(
  binary: string,
  env: NodeJS.ProcessEnv = process.env,
): EngineProcess {
  const child: ChildProcessWithoutNullStreams = spawn(binary, [], { stdio: "pipe", env });
  const client = new EngineClient({ readable: child.stdout, writable: child.stdin });

  const errorListeners: ((error: Error) => void)[] = [];
  let spawnError: Error | undefined;
  // Attached immediately: without a listener, a spawn error is an uncaught exception.
  child.on("error", (error: Error) => {
    spawnError = error;
    for (const listener of errorListeners) {
      listener(error);
    }
  });

  return {
    client,
    onStderr(listener) {
      child.stderr.setEncoding("utf8");
      child.stderr.on("data", (line: string) => listener(line.trimEnd()));
    },
    onExit(listener) {
      child.on("exit", (code) => listener(code));
    },
    onError(listener) {
      if (spawnError) {
        listener(spawnError);
        return;
      }
      errorListeners.push(listener);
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
