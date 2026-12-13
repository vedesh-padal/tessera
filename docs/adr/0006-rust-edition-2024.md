# 0006 — Rust edition 2024

## Status

Accepted.

## Context

`02 §6.2` pinned **Rust 2021** when the specification was written. Edition 2024 has been stable since Rust 1.85, and the workspace is roughly 1,300 lines of scaffold: 18 crates, no adapters, no async bodies, no `unsafe`, no `gen` identifiers, no return-position `impl Trait`.

That makes the migration cost near zero **now**, and it grows with every adapter. `TASK-005` is the first task that writes real parsing code, so this is the last cheap moment.

The pinned toolchain is 1.100.1 (`rust-toolchain.toml`) and `[workspace.package] rust-version` is 1.100 — both well past the 1.85 floor.

## Decision

- Every workspace member uses `edition = "2024"`, set once in `[workspace.package]`.
- The workspace uses `resolver = "3"`.
- `rustfmt.toml` formats with `edition = "2024"`.

## Consequences

- **Resolver 3**: dependency resolution is MSRV-aware, so a dependency that requires a newer `rust-version` than ours is not selected silently.
- **`unsafe_op_in_unsafe_fn` is warn-by-default**: moot today, because `[workspace.lints.rust] unsafe_code = "forbid"` rejects `unsafe` outright (ADR-adjacent rule kept in `docs/rust-conventions.md`).
- **`gen` is a reserved keyword**: any identifier named `gen` must be raw (`r#gen`) or renamed. None exist today; new code must not introduce one.
- **Return-position `impl Trait` captures all in-scope lifetimes** by default. There is no RPIT in the workspace; new code that wants the 2021 capture rules states `use<>` explicitly.
- **`static mut` references are errors** and `extern` blocks must be marked `unsafe`. Neither appears in the scaffold.
- **Reversal is not free.** Once the adapters land, going back to 2021 is a larger change than this one; the ADR is append-only, so a reversal would be a new ADR that supersedes this one.
- **MSRV stays 1.100**, which satisfies edition 2024 with margin; no dependency changes.

## Links

- `02 §6.2` (engine technology choices)
- `Cargo.toml` (`[workspace.package]`, `[workspace.lints]`)
- `rustfmt.toml`
- `TASK-005` (first adapter; the deadline this decision was taken before)
