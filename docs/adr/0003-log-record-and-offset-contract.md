# ADR 0003: The log contract — records, offsets, and the append/read API

**Status:** Accepted · **Date:** 2026-10-12

## Context

The first engine code defines the log's API. That API is the log-level part of the guarantees Riptide makes: what a record is, what an offset is, and what `append` and `read` promise. Segments, the index, crash recovery, and every invariant check against this contract, so it is decided before the code.

Kafka reference points (checked against the official documentation on 2026-10-12):

- A v2 record holds `attributes`, `timestampDelta`, `offsetDelta`, `key`, `value`, and `headers`. Batches carry a `baseOffset`.
- "The offset for a message never changes. It is the permanent identifier for a position in the log."
- With log compaction, "all offsets remain valid positions in the log, even if the message with that offset has been compacted away". A compacted Kafka log has offset gaps. Only the uncompacted head has "dense, sequential offsets".
- `OFFSET_OUT_OF_RANGE`: "The requested offset is not within the range of offsets maintained by the server."

## Decisions

1. **A record is value bytes only**, in a struct: `Record { value: Vec<u8> }`.
   - Rejected: an optional key and a value. No milestone 1 feature reads a key (no partitioning, no compaction).
   - Rejected: Kafka's full field set. A timestamp set by the log means a wall-clock read inside the engine, and that breaks replay from a seed (principle 3).
   - The struct lets fields be added later without changing every signature.
2. **Offsets are a newtype, `Offset(u64)`.** Rejected: a plain `u64`. The index maps offset to byte position, and both are `u64`. With the newtype, a swap of the two is a compile error, at no runtime cost.
3. **A `Log` trait, with an in-memory `MemLog` that stays.** `MemLog` is the reference model. The disk log must give the same answers as `MemLog` for any sequence of operations (differential testing). Rejected: one concrete struct that the disk log replaces later. That code would be thrown away, and the reference model would be lost. Both implementations use one error type, `LogError`, so their results compare directly.
4. **`read` tells "caught up" apart from "impossible".** `read(next_offset)` returns `Ok(None)`: a consumer that waits for new data, which is normal. `read(o)` with `o > next_offset` returns `Err(LogError::OffsetOutOfRange { requested, next })`. Rejected: `Option` only, which hides a consumer that jumped ahead. Rejected: an error for both, which makes normal waiting look like a failure.

## The three promises

These become invariant checks:

1. **The log assigns offsets.** No write API accepts an offset.
2. **Offsets are dense and monotonic.** Each `append` returns the previous `next_offset`. After *k* appends to an empty log, the returned offsets are exactly `0..k`. This is stronger than Kafka, which allows gaps after compaction. It holds because milestone 1 has no compaction.
3. **Records are immutable.** When `read(o)` returns a record, it returns the same record forever.

## Consequences

- The contract is explicit and machine-checkable before any storage exists. The disk log uses the same trait. `MemLog` gives the harness a reference model that is correct by inspection.
- Adding a key or any other field later changes the on-disk format. So each on-disk record carries a format-version byte.
- Records have no key, so linearizability workloads must make their values unique themselves.
- Still open: replication-level guarantees (acknowledgement levels, the high watermark, exactly-once intent) are decided with replication. If compaction is added, promise 2 weakens to "monotonic, with gaps" through a new ADR.
