# ADR 0001: A Cargo workspace that starts with the engine crate only

**Status:** Accepted · **Date:** 2026-08-07

## Context

Riptide has two parts. The **engine** (the log core, then Raft replication) is the system under test. The **harness** (invariant catalog, deterministic simulator, fault injection, agent loop) verifies it. The dependency must go one way only: the engine knows nothing about the harness, and the harness reaches into the engine through trait seams. Deterministic simulation depends on this. The same engine code must run in production and inside the simulator without changes.

The repository layout must make that direction enforceable.

## Options

1. **One crate for everything.** Simplest. But the one-way rule becomes a comment. Nothing stops engine code from importing harness types.
2. **A workspace with `riptide-engine` and `riptide-harness` from the start.** The architecture is visible from the first commit. But the harness crate stays empty until the first invariant exists, and the compiler has nothing to enforce between two empty crates.
3. **A workspace with `riptide-engine` only. Add `riptide-harness` when the first invariant is written.**

## Decision

**Option 3.** The root `Cargo.toml` is a virtual manifest (`resolver = "3"`) with one member, `riptide-engine` (a library crate, `edition = "2024"`). `riptide-harness` becomes a second member when the invariant catalog starts. The engine's `[dependencies]` never lists the harness crate.

## Consequences

- When both crates exist, an engine import of a harness type is a compile error. A missing dependency edge cannot be worked around.
- One `Cargo.lock` at the root means all crates use the same dependency versions.
- One refactor is planned: moving the first invariant code into the new harness crate.
- Revisit `[workspace.package]` shared fields when there are two or more members.
