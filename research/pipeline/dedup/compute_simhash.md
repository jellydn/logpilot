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

This was the plan before the proof. The results below say what the proof needed.

- `split_words` and `hash_word` are `external_body` with the small contracts the plan shows, each with a `// TRUSTED:` comment.
- Replace the `iter_mut().enumerate()` loops with index loops if Verus refuses them. This is not probed yet.
- The loop invariant for the counters is `hv[i] == 2 * ones_at(prefix, i) - prefix.len()` for each i below 64. The final loop builds `simhash_value(hashes@, i)`.
- The proof needs `bit_vector` facts about `(h >> i) & 1` and `1 << i`.

## Proof results

- `simhash_from_hashes` and `compute_simhash` use index loops in place of the iterator loops. The results are the same, and the 148 library tests pass.
- The counter invariant is `hv[j] == 2 * ones_at(hashes.take(k), j) - k`. The final loop keeps `simhash == simhash_value(hashes, i)` and `simhash < two_pow(i)`, with `lemma_two_pow_is_shl` linking `two_pow(i)` to `1u64 << i`.
- The empty-text clause follows from `words_of(text).len() <= text.len()` and `lemma_simhash_value_empty`.
- Hand mutants on the counter sign, the `> 0` test and the hashed words fail verification. A mutant that uses `Vec::new()` in place of `Vec::with_capacity` survives, because the contract says nothing about memory.
- The engineer answered the `i32::MAX` question: keep the precondition and check it at run time. `normalize_content` can make a text longer (`:1` becomes `: [LINE]`; an adversary showed that 512 MiB of `:1` grows to 2^31 characters), so `find_duplicate` and `add_signature` now skip a normalized text longer than `i32::MAX` bytes before they call `compute_simhash`. Bytes bound characters in UTF-8, so the check is enough and costs O(1).
- Outside this unit, `add_signature` adds to `insertion_queue` on every call, so repeated lines grow it without limit. That is issue #86.
- Attack round 1 at `9dc7aca`: two adversaries (GPT-6.3 Astra and DeepSeek V4.1) each ran the checker themselves (exit 0, 40 and 71 verified, 0 errors) and found no input where the code and the contract disagree.
- `pdd-kit tool verus mutate --kind code` on the five source files ran 60 mutants chosen from 495 sites: 20 killed, 35 survived, 5 unviable. The 5 mutants in a verified body (all in `simhash_from_hashes`) were killed. Every survivor is in code Verus does not check: 17 in `#[test]` functions and SPOT inputs, 11 in refuted tests, which compile only under their own `pdd_refute` cfg, and 7 in plain Rust outside `verus!`. `spec-quality --phase prove` reads this as FAIL (36%), because the tool mutates whole files, tests included. The adversaries' 26 hand mutants cover the verified bodies.
