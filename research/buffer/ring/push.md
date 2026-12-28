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

This was the plan before the proof. The results below say what the proof needed.

- `RingBuffer` is inside `verus!` with its private fields, read through closed spec accessors. `LogEntry` has a transparent type spec in `src/verus_specs.rs`, so the SPOTs can read `sequence`.
- The vstd specs of `VecDeque::len`, `pop_front` and `push_back` give the sequence facts. The proof is two cases with no loop.
- The SPOTs build entries with the trusted test helper `entry(sequence)` and read `sequence` through the transparent `LogEntry` type spec. `retention_minutes()` lets a test check the retention.

## Proof results

- Verus proves `new` and `push` with no hints beyond the vstd `VecDeque` specs.
- Hand mutants that change `>=` to `>`, pop the back, skip the pop, or change the capacity all fail verification.
- The engineer answered the capacity-0 question: refuse it at run time. `RingBuffer::new` asserts `capacity > 0` in its verified body (Verus proves the assert from the precondition), `BufferManager::new_in_memory` panics on 0, and `BufferManager::with_persistence` returns a configuration error.
- `RingBuffer::new(usize::MAX, _)` meets `capacity > 0` but panics in `VecDeque::with_capacity` (capacity overflow). The contract says nothing about memory, so the proof does not cover this. A mutant that uses `VecDeque::new()` survives for the same reason.
- Attack round 1 at `9dc7aca`: two adversaries (GPT-6.3 Astra and DeepSeek V4.1) each ran the checker themselves (exit 0, 40 and 71 verified, 0 errors) and found no input where the code and the contract disagree.
- `pdd-kit tool verus mutate --kind code` on the five source files ran 60 mutants chosen from 495 sites: 20 killed, 35 survived, 5 unviable. The 5 mutants in a verified body (all in `simhash_from_hashes`) were killed. Every survivor is in code Verus does not check: 17 in `#[test]` functions and SPOT inputs, 11 in refuted tests, which compile only under their own `pdd_refute` cfg, and 7 in plain Rust outside `verus!`. `spec-quality --phase prove` reads this as FAIL (36%), because the tool mutates whole files, tests included. The adversaries' 26 hand mutants cover the verified bodies.
