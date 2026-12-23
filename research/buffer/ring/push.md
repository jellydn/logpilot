# `RingBuffer::push`: Ring buffer push research

[Research](__research__.md) · [Plan](../../../plans/buffer/ring/push.md) · [Shared evidence](../../__research__.md#shared-evidence)

## Observations

- `push` pops the front when `len >= capacity`, then pushes at the back (`src/buffer/ring.rs:27-33` at `a4dc6ec`).
- With capacity 0, the pop does nothing and the push leaves 1 entry. So `len <= capacity` is false after one push. No caller uses capacity 0 today: `cli/watch.rs` passes 10000, and `BufferManager` passes its own setting through.
- `cleanup` and `clear` only remove entries, so they keep `len <= capacity`. They are out of scope, so no proof covers them.
- The existing test `test_ring_buffer_capacity_eviction` pushes 10 entries into capacity 5 and checks that the oldest is entry 5.

## Rationale

- The buffer bounds the memory of each pane. If it grows past its capacity, memory grows without limit.
- Two clauses split on full and not full. A wrong push that drops the newest entry fails `refute_full_drops_newest`.
- The frame clause stops a push from changing the capacity. A wrong push that grows the capacity would keep the length clause true.

## Proof strategy

This is proposed. No proof ran.

- `RingBuffer` is inside `verus!` with its private fields, read through closed spec accessors. `LogEntry` has a transparent type spec in `src/verus_specs.rs`, so the SPOTs can read `sequence`.
- The vstd specs of `VecDeque::len`, `pop_front` and `push_back` give the sequence facts. The proof is two cases with no loop.
- The SPOTs build entries with the trusted test helper `entry(sequence)` and read `sequence` through the transparent `LogEntry` type spec. `retention_minutes()` lets a test check the retention.
