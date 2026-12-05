# ADR 0002: Lean 4 for unbounded safety proofs, next to the model checkers

**Status:** Accepted · **Date:** 2026-09-23

## Context

Milestone 2 checks the design and the code with TLA+, Stateright, Kani, and Verus.

- **TLA+ (TLC) and Stateright are model checkers.** They search every state of a *bounded* configuration, for example 3 nodes and 5 terms. A clean run proves "no violation in this model". It does not prove "no violation for any cluster size".
- **Kani** checks Rust code up to a fixed bound. **Verus** proves properties of individual Rust functions. Neither states a theorem about the protocol across all cluster sizes and election histories.

So no tool in the plan proves a Raft safety property for *any* cluster size and *any* sequence of elections.

## Options

1. **Keep the four tools.** No extra work. The design proofs stay bounded.
2. **Replace TLA+ or Stateright with an interactive prover.** A prover can express everything a model checker can. But it loses the fast, automatic, push-button search that makes TLA+ the usual first tool for teams that verify distributed systems.
3. **Add an interactive prover as an extra layer** after the model checkers and before the code-level proofs.

## Decision

**Option 3, with Lean 4.** Milestone 2 adds an inductive proof in Lean 4 of one Raft safety property (Leader Completeness or Log Matching) for any cluster size and any election history. The checking order becomes TLA+ → Stateright → Lean → Kani → Verus.

Lean 4 instead of Coq or Isabelle/HOL: its ecosystem is growing fast in this area. In 2026 it has published work on consensus-protocol proofs and an actively developed computer-science library (`CSLib`).

## Consequences

- Milestone 2 goes from bounded automatic search, to an unbounded hand-written proof, to proofs about the actual code.
- The Lean proof is about the **design**, like the TLA+ and Stateright models. It does not connect to the Rust code. Revisit this if Rust-to-Lean verification tools become practical.
- Which property to prove is decided when the Lean work starts.
