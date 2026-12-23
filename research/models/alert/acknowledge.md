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

This is proposed. No proof ran.

- `Alert`, `AlertStatus` and `AlertType` stay outside `verus!`, because Verus refuses their serde derives. Transparent type specs in `src/verus_specs.rs` give Verus their fields and variants.
- `Uuid` and `DateTime<Utc>` get opaque type specs. `Utc::now` gets an `assume_specification` that says only that it returns.
- The SPOTs compare the status with `match`, because `==` on a derived `PartialEq` needs care in Verus.
- The body compares `self.status == AlertStatus::Active` with the derived `PartialEq`. A reviewer's probe with the same type spec could not prove that this `==` means `is Active`. When proving the body, use `matches!(self.status, AlertStatus::Active)`, or give `==` a spec.
