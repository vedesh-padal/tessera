# Security policy

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

Use GitHub’s private vulnerability reporting for this repository, or contact a maintainer directly. Include:

- affected version/commit;
- reproduction steps or a proof of concept;
- impact (data exposure, code execution, path traversal, prompt injection, etc.);
- any suggested fix.

We will acknowledge within a reasonable time, investigate, and coordinate disclosure.

## Scope

Tessera is local-first. The highest-risk areas are:

- the webview (XSS via code names/comments, CSP bypass, remote resource loads);
- path handling in overlays, CLI and MCP (traversal, symlink escapes);
- the engine protocol (malformed JSON, huge payloads, resource exhaustion);
- AI prompt injection from repository content;
- terminal/agent dispatch (command injection, auto-run);
- supply chain (engine binary, dependencies, grammar packages);
- secret handling (API keys, GitHub tokens, logs).

The spec’s threat model is in [docs/spec/06-vscode-protocol-nfr.md](docs/spec/06-vscode-protocol-nfr.md) §17.

## Safe defaults

- The engine does not execute repository code.
- AI features require explicit consent for cloud providers.
- Agent tools are read-only by default; overlay writes are opt-in and path-restricted.
- Telemetry is off by default.
- The webview cannot navigate or load remote resources.

## Supported versions

Pre-release: only the latest commit on `main` is supported. A support table will be added at the first public release.
