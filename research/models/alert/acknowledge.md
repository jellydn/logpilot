# `Alert::acknowledge`: Alert acknowledge research

[Research](__research__.md) · [Plan](../../../plans/models/alert/acknowledge.md) · [Shared evidence](../../__research__.md#shared-evidence)

## Observations

- `acknowledge` changes the status and the time only when the status is `Active` (`src/models/alert.rs:95-100` at `a4dc6ec`).
- All fields of `Alert` are `pub`. Code outside the methods can set any status and time, and serde can load any pair.
- `AlertEngine::acknowledge` calls it through `DashMap::get_mut` and stays trusted.

## Rationale

- A second acknowledge must keep the first time. A wrong body that always sets the time fails `spot_ack_twice_keeps_time`.
- A Resolved alert must not come back. A wrong body that sets Acknowledged from any status fails `refute_ack_reopens_resolved`.
- The plan does not state "Acknowledged means a time is set" as a type invariant, because public fields and serde can break it. That is a spec gap the engineer may want closed.

## Proof strategy

This was the plan before the proof. The results below say what the proof needed.

- `Alert`, `AlertStatus` and `AlertType` stay outside `verus!`, because Verus refuses their serde derives. Transparent type specs in `src/verus_specs.rs` give Verus their fields and variants.
- `Uuid` and `DateTime<Utc>` get opaque type specs. `Utc::now` gets an `assume_specification` that says only that it returns.
- The SPOTs compare the status with `match`, because `==` on a derived `PartialEq` needs care in Verus.
- The body compares `self.status == AlertStatus::Active` with the derived `PartialEq`. A reviewer's probe with the same type spec could not prove that this `==` means `is Active`. When proving the body, use `matches!(self.status, AlertStatus::Active)`, or give `==` a spec.

## Proof results

- The body now tests the status with `matches!(self.status, AlertStatus::Active)`, as the strategy said. Verus then proves it with no hints.
- Hand mutants `if true` and a dropped time fail verification. A mutant that records `self.triggered_at` in place of `Utc::now()` survives: the contract says only that a time is set, as the plan states.
- Attack round 1 at `9dc7aca`: two adversaries (GPT-6.3 Astra and DeepSeek V4.1) each ran the checker themselves (exit 0, 40 and 71 verified, 0 errors) and found no input where the code and the contract disagree.
- `pdd-kit tool verus mutate --kind code` on the five source files ran 60 mutants chosen from 495 sites: 20 killed, 35 survived, 5 unviable. The 5 mutants in a verified body (all in `simhash_from_hashes`) were killed. Every survivor is in code Verus does not check: 17 in `#[test]` functions and SPOT inputs, 11 in refuted tests, which compile only under their own `pdd_refute` cfg, and 7 in plain Rust outside `verus!`. `spec-quality --phase prove` reads this as FAIL (36%), because the tool mutates whole files, tests included. The adversaries' 26 hand mutants cover the verified bodies.
