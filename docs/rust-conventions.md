# Rust conventions

What a lint cannot express. Everything else is enforced by `Cargo.toml` (`[workspace.lints]`),
`rustfmt.toml`, `clippy.toml` and `deny.toml`.

## Errors

- Libraries use `thiserror` for typed errors: one enum per module boundary, `#[non_exhaustive]` on the public ones.
- No `anyhow` in a library. It is allowed at the binary edge only: `tess-cli/src/main.rs`, `tess-daemon/src/main.rs`.
- Never return `String` as an error. Carry the source error and add context at the edge.
- `unwrap`/`expect` are for broken invariants, with a message. Never for input, IO, parsing or a lock you did not create.

## Modules

- `lib.rs` is the public surface: crate docs and re-exports, nothing else.
- One concern per module. No `mod.rs`: `foo.rs` beside `foo/`.
- Tests live with the code (`#[cfg(test)] mod tests`) or in `tests/` when they cross the public API.

## Safety

- No `unsafe` in v1. The workspace lint forbids it. If a dependency forces a wrapper, the wrapper is reviewed alone and the reason is in the commit.

## Dependencies

- Ask before adding a crate. Say what it replaces, what the std-only alternative costs, and why that is not enough.
- One version of a crate across the workspace. `deny.toml` fails wildcards and unknown registries.
- A dependency that changes the process model, protocol or storage is an ADR, not a task detail.
