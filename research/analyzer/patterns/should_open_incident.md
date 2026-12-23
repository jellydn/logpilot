# `should_open_incident`: Incident rule research

[Research](__research__.md) · [Plan](../../../plans/analyzer/patterns/should_open_incident.md) · [Shared evidence](../../__research__.md#shared-evidence)

## Observations

- The rule is `is_recurring || (is_new && severity.is_severe())` at `src/analyzer/patterns.rs:160` (at `a4dc6ec`).
- `is_severe` is `matches!(self, Severity::Error | Severity::Fatal)`. Commit `dc06572` made `Unknown` not severe.
- `tests/test_parser_properties.rs` already checks the rule with proptest. That is a test, not a proof.

## Rationale

- The rule decides if a person gets an incident. A wrong answer either hides a failure or floods the list.
- Two clauses split the rule by `is_recurring`. A wrong rule that ignores the level for new patterns fails the second clause on `(true, false, Warn)`.
- A wrong rule that treats `Unknown` as severe, as before `dc06572`, fails on `(true, false, Unknown)`.

## Proof strategy

This was the plan before the proof. The results below say what the proof needed.

- Remove `external_body` from `should_open_incident` and `is_severe`. Both bodies are one expression, so Verus should prove them with no hints.
- The SPOTs call the function with each case. Verus proves them from the contract alone, and `cargo test` runs the real body.
- Run `pdd-kit tool verus mutate --kind spec` on the two clauses. A mutant that swaps `&&` for `||` must die on `spot_known_fatal_stays_closed`.

## Proof results

- Verus proves `should_open_incident` and `is_severe` with no hints.
- Hand mutants that drop `is_new`, drop the level check, or make `Unknown` severe all fail verification.
- Outside this unit, `Severity`'s derived order puts `Unknown` above `Fatal`, so `>=` filters in `BufferManager` and `cli/watch.rs` treat unknown lines as severe. That is issue #87; the proven rule uses `is_severe` and is not affected.
- Attack round 1 at `9dc7aca`: two adversaries (GPT-6.3 Astra and DeepSeek V4.1) each ran the checker themselves (exit 0, 40 and 71 verified, 0 errors) and found no input where the code and the contract disagree.
- `pdd-kit tool verus mutate --kind code` on the five source files ran 60 mutants chosen from 495 sites: 20 killed, 35 survived, 5 unviable. The 5 mutants in a verified body (all in `simhash_from_hashes`) were killed. Every survivor is in code Verus does not check: 17 in `#[test]` functions and SPOT inputs, 11 in refuted tests, which compile only under their own `pdd_refute` cfg, and 7 in plain Rust outside `verus!`. `spec-quality --phase prove` reads this as FAIL (36%), because the tool mutates whole files, tests included. The adversaries' 26 hand mutants cover the verified bodies.
