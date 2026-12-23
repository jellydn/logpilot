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

This is proposed. No proof ran.

- Prove a lemma that `nat_count_ones(x as nat) == differing_bits(a, b, 64)` when `x == a ^ b`. Do it by induction on the bit place, with `bit_vector` steps for one bit.
- The SPOTs evaluate `differing_bits` on constants with `assert(…) by (compute)`, and Verus checks them. The lemma that connects `count_ones` to `differing_bits` is still to be proven.
