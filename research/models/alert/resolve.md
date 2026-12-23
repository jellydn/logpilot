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

This is proposed. No proof ran.

- The body is one assignment, so Verus should prove it with no hints. `Alert` is visible to Verus through its transparent type spec.
- It shares `same_identity` and the type specs with the acknowledge plan.
