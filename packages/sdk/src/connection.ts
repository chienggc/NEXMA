import { spawn, type ChildProcess } from "node:child_process";
import { createInterface, type Interface as ReadlineInterface } from "node:readline";
import { randomUUID } from "node:crypto";
import type { ProtocolRequest, ProtocolResponse } from "./types.js";

interface PendingRequest {
  resolve: (data: unknown) => void;
  reject: (err: Error) => void;
  timer: ReturnType<typeof setTimeout>;
}

export interface ConnectionOptions {
  binaryPath?: string;
  platform?: string;
  device?: string;
  app?: string;
  timeout?: number;
}

export class EngineConnection {
  private process: ChildProcess | null = null;
  private reader: ReadlineInterface | null = null;
  private pending = new Map<string, PendingRequest>();
  private binaryPath: string;
  private platform: string;
  private device?: string;
  private app?: string;
  private defaultTimeout: number;
  private started = false;
  private sessionId = "";
  private stderrChunks: string[] = [];

  constructor(options: ConnectionOptions = {}) {
    this.binaryPath = options.binaryPath ?? "nexma";
    this.platform = options.platform ?? "android";
    this.device = options.device;
    this.app = options.app;
    this.defaultTimeout = options.timeout ?? 30_000;
  }

  async start(): Promise<string> {
    if (this.started) return this.sessionId;

    const args = ["serve", "--platform", this.platform];
    if (this.device) args.push("--device", this.device);
    if (this.app) args.push("--app", this.app);

    const child = spawn(this.binaryPath, args, {
      stdio: ["pipe", "pipe", "pipe"],
      env: { ...process.env, RUST_LOG: "info" },
    });

    this.process = child;

    child.stderr?.on("data", (chunk: Buffer) => {
      this.stderrChunks.push(chunk.toString());
      if (this.stderrChunks.length > 100) this.stderrChunks.shift();
    });

    child.on("exit", (code: number | null, signal: string | null) => {
      this.started = false;
      const reason = signal ? `signal ${signal}` : `exit code ${code}`;
      for (const [id, req] of this.pending) {
        req.reject(new Error(`Engine process terminated (${reason})`));
        clearTimeout(req.timer);
        this.pending.delete(id);
      }
    });

    this.reader = createInterface({ input: child.stdout! });
    this.reader.on("line", (line: string) => {
      this.handleLine(line);
    });

    this.started = true;

    await this.send("ping", {});

    const result = (await this.send("createSession", {})) as {
      sessionId: string;
    };
    this.sessionId = result.sessionId;

    return this.sessionId;
  }

  async stop(): Promise<void> {
    if (!this.started || !this.process) return;
    this.started = false;

    try {
      await this.send("destroySession", {}).catch(() => {});
    } finally {
      this.reader?.close();
      this.reader = null;
      this.process.stdin?.end();
      this.process.kill("SIGTERM");
      this.process = null;

      for (const [id, req] of this.pending) {
        clearTimeout(req.timer);
        req.reject(new Error("Connection stopped"));
        this.pending.delete(id);
      }
    }
  }

  async send(
    command: string,
    payload: Record<string, unknown>,
    timeout?: number,
  ): Promise<unknown> {
    if (!this.started || !this.process?.stdin?.writable) {
      throw new Error("Engine connection not started. Call start() first.");
    }

    const requestId = randomUUID();
    const request: ProtocolRequest = {
      protocolVersion: "1",
      sessionId: this.sessionId,
      requestId,
      command,
      payload,
    };
    const timeoutMs = timeout ?? this.defaultTimeout;

    return new Promise<unknown>((resolve, reject) => {
      const timer = setTimeout(() => {
        this.pending.delete(requestId);
        reject(
          new Error(
            `Engine command "${command}" timed out after ${timeoutMs}ms`,
          ),
        );
      }, timeoutMs);

      this.pending.set(requestId, { resolve, reject, timer });

      const line = JSON.stringify(request) + "\n";
      this.process!.stdin!.write(line, (err: Error | null | undefined) => {
        if (err) {
          clearTimeout(timer);
          this.pending.delete(requestId);
          reject(new Error(`Failed to write to engine: ${err.message}`));
        }
      });
    });
  }

  isConnected(): boolean {
    return this.started && this.process !== null;
  }

  getSessionId(): string {
    return this.sessionId;
  }

  getStderr(): string {
    return this.stderrChunks.join("");
  }

  private handleLine(line: string): void {
    let response: ProtocolResponse;
    try {
      response = JSON.parse(line) as ProtocolResponse;
    } catch {
      return;
    }

    const pending = this.pending.get(response.requestId);
    if (!pending) return;

    clearTimeout(pending.timer);
    this.pending.delete(response.requestId);

    if (response.success) {
      pending.resolve(response.data);
    } else {
      const errMsg = response.error?.message ?? "Unknown engine error";
      const errCode = response.error?.code ?? "UNKNOWN";
      pending.reject(new Error(`[${errCode}] ${errMsg}`));
    }
  }
}
