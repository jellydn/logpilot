# `Deduplicator::compute_simhash`: SimHash research

[Research](__research__.md) · [Plan](../../../plans/pipeline/dedup/compute_simhash.md) · [Shared evidence](../../__research__.md#shared-evidence)

## Observations

- The body splits the text with `split_whitespace`, hashes each word with `DefaultHasher`, and counts each bit in an `[i32; 64]` (`src/pipeline/dedup.rs:100-130` at `a4dc6ec`).
- Bit i of the result is 1 when its counter is above 0, so a tie gives 0 and no words give 0.
- Each counter is an `i32`. A text with more than 2^31 − 1 words would overflow it. That needs a text of more than 2 GiB, so it is a hypothesis about inputs, not an observed defect.
- `normalize_content`, `find_duplicate` and `add_signature` use regex and stay trusted. They do not check the length of the text.

## Rationale

- `DefaultHasher` and `split_whitespace` are opaque to Verus. So a test of `compute_simhash` can pin only the empty text.
- The plan moves the bit counting into `simhash_from_hashes(&[u64])`. Its tests pin exact bits, such as `[0b101, 0b100, 0b001] → 0b101` and the tie `[1, 0] → 0`.
- A rejected option kept all the code in `compute_simhash` and added trusted ASCII rules for `split_whitespace`. That adds trust and still pins few values.
- The cost of the chosen option is one `Vec<u64>` for each text. That is not measured.

## Proof strategy

This is proposed. No proof ran.

- `split_words` and `hash_word` are `external_body` with the small contracts the plan shows, each with a `// TRUSTED:` comment.
- Replace the `iter_mut().enumerate()` loops with index loops if Verus refuses them. This is not probed yet.
- The loop invariant for the counters is `hv[i] == 2 * ones_at(prefix, i) - prefix.len()` for each i below 64. The final loop builds `simhash_value(hashes@, i)`.
- The proof needs `bit_vector` facts about `(h >> i) & 1` and `1 << i`.
