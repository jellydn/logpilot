# `Deduplicator::hamming_distance`: Hamming distance research

[Research](__research__.md) · [Plan](../../../plans/pipeline/dedup/hamming_distance.md) · [Shared evidence](../../__research__.md#shared-evidence)

## Observations

- The body is `(a ^ b).count_ones()` at `src/pipeline/dedup.rs:144` (at `a4dc6ec`).
- vstd specifies `u64::count_ones` as `nat_count_ones(i as nat) as u32`.
- `find_duplicate` calls it with a threshold of 3 bits.

## Rationale

- The spec counts differing bits place by place. It does not restate the body, so a wrong body such as `(a & b).count_ones()` fails `spot_two_bits_differ`.
- `spot_top_bit_counts` catches a loop that stops at 63 bits.

## Proof strategy

This was the plan before the proof. The results below say what the proof needed.

- Prove a lemma that `nat_count_ones(x as nat) == differing_bits(a, b, 64)` when `x == a ^ b`. Do it by induction on the bit place, with `bit_vector` steps for one bit.
- The SPOTs evaluate `differing_bits` on constants with `assert(…) by (compute)`, and Verus checks them. The lemma that connects `count_ones` to `differing_bits` is still to be proven.

## Proof results

- The body stays `(a ^ b).count_ones()`. Four lemmas prove it: one step of `nat_count_ones`, the shift induction to 63 bits, the top bit, and `differing_bits(a, b, n) == set_bits_below(a ^ b, n)` with one `bit_vector` step per bit. The lemmas live in `src/pipeline/dedup_proofs.rs`, which only the verifier compiles.
- Hand mutants `(a & b)` and `count_ones() + 1` fail verification.
- Attack round 1 at `9dc7aca`: two adversaries (GPT-6.3 Astra and DeepSeek V4.1) each ran the checker themselves (exit 0, 40 and 71 verified, 0 errors) and found no input where the code and the contract disagree.
- `pdd-kit tool verus mutate --kind code` on the five source files ran 60 mutants chosen from 495 sites: 20 killed, 35 survived, 5 unviable. The 5 mutants in a verified body (all in `simhash_from_hashes`) were killed. Every survivor is in code Verus does not check: 17 in `#[test]` functions and SPOT inputs, 11 in refuted tests, which compile only under their own `pdd_refute` cfg, and 7 in plain Rust outside `verus!`. `spec-quality --phase prove` reads this as FAIL (36%), because the tool mutates whole files, tests included. The adversaries' 26 hand mutants cover the verified bodies.
