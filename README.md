# riptide

A Kafka-shaped replicated log engine in Rust, and the verification harness that makes it trustworthy.

The engine is a durable, segmented, append-only log, replicated with Raft. The harness is the main point of the project: an explicit invariant catalog, a deterministic simulator that runs a whole cluster on a seeded clock, fault injection in the style of FoundationDB's BUGGIFY, and an agent whose changes the harness must accept before they count. Design decisions are recorded in [`docs/adr/`](docs/adr/).

> **Status: early.** The log contract ([ADR 0003](docs/adr/0003-log-record-and-offset-contract.md)) and an in-memory reference log, `MemLog`, are in place. The disk log is being written.

## Milestones

1. **Build and harness.** A single-node log with segments, an index, fsync, and crash recovery. Raft replication: elections, log replication, commitment, the high watermark, fencing. Then the harness: the invariant catalog, deterministic simulation with trace shrinking, fault injection (network drops, delays, partitions, torn writes, crashes, clock skew), and an agent loop gated by the harness.
2. **Prove it.** Formal methods on the same invariants: TLA+ and Stateright (bounded model checking), Lean 4 (an unbounded safety proof), Kani and Verus (proofs about the Rust code), and telemetry that checks the invariants in a running system.
3. **Evolve it.** An optimizer that proposes engine variants, runs them in a Wasmtime sandbox, requires a proof or a harness pass before it accepts one, compares them in shadow mode, and swaps them in without downtime.

## Principles

1. **A weak harness cannot be made up for by a better model.** Every part of the project makes the harness more complete or more trustworthy.
2. **The engine never panics.** Errors are values (`Result`, typed errors). A panic is a bug.
3. **Every failure replays from a seed.** If the simulator finds a bug, one seed reproduces it exactly. A failure that does not replay is a harness bug, and it is fixed first.
4. **Invariants are explicit and machine-checkable.** Correctness is written down in the invariant catalog, so no change can quietly redefine it.
5. **One invariant, many checkers.** Each invariant is defined once and checked everywhere: runtime assertions, simulation, model checking, and telemetry.
6. **Kafka-shaped, not Kafka.** Riptide keeps Kafka's semantic guarantees (ordering, permanent offsets, exactly-once intent). It does not implement Kafka's wire protocol or client compatibility.
7. **Local only.** Everything runs on one machine. No cloud and no cluster deployment. A "deploy" in milestone 3 is an in-process WASM swap.

## Decisions so far

| ADR | Decision |
|---|---|
| [0001](docs/adr/0001-cargo-workspace-engine-first.md) | A Cargo workspace that starts with the engine crate only |
| [0002](docs/adr/0002-lean-for-unbounded-safety-proofs.md) | Lean 4 for unbounded safety proofs, next to the model checkers |
| [0003](docs/adr/0003-log-record-and-offset-contract.md) | The log contract: records, offsets, and the append/read API |

## Building

riptide needs Rust 1.85 or later (edition 2024).

```bash
cargo build
cargo test
```

## Layout

```
Cargo.toml          workspace root (virtual manifest)
riptide-engine/     the engine: the log, later Raft replication
docs/adr/           architecture decision records
```
