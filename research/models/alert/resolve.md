# `Alert::resolve`: Alert resolve research

[Research](__research__.md) · [Plan](../../../plans/models/alert/resolve.md) · [Shared evidence](../../__research__.md#shared-evidence)

## Observations

- `resolve` sets the status to `Resolved` and nothing else (`src/models/alert.rs:102-104` at `a4dc6ec`).
- No field records when an alert was resolved. `Incident` has its own `resolve`, which is out of scope.
- `AlertEngine::resolve` calls it through `DashMap::get_mut` and stays trusted.

## Rationale

- Resolve must keep the acknowledgement time. A wrong body that resets the alert fails `refute_resolve_clears_ack_time`.
- Resolved is the last status, because no method leaves it. The acknowledge plan checks that acknowledge keeps it.

## Proof strategy

This was the plan before the proof. The results below say what the proof needed.

- The body is one assignment, so Verus should prove it with no hints. `Alert` is visible to Verus through its transparent type spec.
- It shares `same_identity` and the type specs with the acknowledge plan.

## Proof results

- Verus proves the one assignment with no hints.
- Hand mutants that set another status or clear the acknowledgement time fail verification.
- Attack round 1 at `9dc7aca`: two adversaries (GPT-6.3 Astra and DeepSeek V4.1) each ran the checker themselves (exit 0, 40 and 71 verified, 0 errors) and found no input where the code and the contract disagree.
- `pdd-kit tool verus mutate --kind code` on the five source files ran 60 mutants chosen from 495 sites: 20 killed, 35 survived, 5 unviable. The 5 mutants in a verified body (all in `simhash_from_hashes`) were killed. Every survivor is in code Verus does not check: 17 in `#[test]` functions and SPOT inputs, 11 in refuted tests, which compile only under their own `pdd_refute` cfg, and 7 in plain Rust outside `verus!`. `spec-quality --phase prove` reads this as FAIL (36%), because the tool mutates whole files, tests included. The adversaries' 26 hand mutants cover the verified bodies.
