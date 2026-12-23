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

This is proposed. No proof ran.

- Remove `external_body` from `should_open_incident` and `is_severe`. Both bodies are one expression, so Verus should prove them with no hints.
- The SPOTs call the function with each case. Verus proves them from the contract alone, and `cargo test` runs the real body.
- Run `pdd-kit tool verus mutate --kind spec` on the two clauses. A mutant that swaps `&&` for `||` must die on `spot_known_fatal_stays_closed`.
