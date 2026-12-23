Status: ready to prove

# Alert Resolve Specification

| Author(s) | Tags |
| --- | --- |
| jellydn | `models`, `alerts`, `state-machine`, `verus` |

# Summary

- **What it does:** Marks an alert as done, from any status.
- **Entrypoints:**
  - `Alert::resolve()` → `resolve`: Makes the alert Resolved from every status and keeps its acknowledgement time.

[Plan](__plan__.md) · [Research](../../../research/models/alert/resolve.md) · [Proof strategy](../../../research/models/alert/resolve.md#proof-strategy) · [Glossary](../../glossary.md)

```mermaid
stateDiagram-v2
  Active --> Resolved: resolve
  Acknowledged --> Resolved: resolve
  Resolved --> Resolved: resolve
  Resolved --> [*]
```

**Caption:** resolve moves every status to Resolved. Nothing leaves Resolved. AlertEngine::resolve calls it through DashMap and stays trusted.

The alert is read field by field. Resolve reads no clock and records no time.

## Decisions

- Still open: should an alert record when it was resolved? Today it does not. Until someone answers, the plan keeps the code as it is.
- Still open: may an Active alert become Resolved without an acknowledgement? Today it may, and its acknowledgement time stays empty. Until someone answers, the plan assumes yes.
- **May the plan write these contracts into the source files?** The first request said "plan only". **Answer:** Yes, on the branch, with the two reviews. [chat, 23 Dec 03:07 UTC](pdd-chat:pkd814b683?at=2026-12-23T03%3A07%3A59.749Z)
- **Permission to prove:** The engineer asked to prove these plans under the recorded assumptions. The open questions stay open, and any result that depends on them is conditional. [chat, 23 Dec 07:27 UTC](pdd-chat:pk88e4228d?at=2026-12-23T07%3A27%3A03.658Z)

# Entrypoints

## 1. `Alert::resolve()` → [`resolve`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L92-L100)

- **Description:** Makes the alert Resolved from every status and keeps its acknowledgement time.

### Formal Spec

<details>
<summary>Formal spec</summary>

[`src/models/alert.rs:92-100`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L92-L100)

```rust
pub fn resolve(&mut self)
    ensures
        // Resolving an alert makes it Resolved, from every status.
        final(self).status is Resolved,
        // Resolving keeps the time of acknowledgement as it was.
        final(self).acknowledged_at == old(self).acknowledged_at,
        // Resolving never changes the alert's id, type, links, values, time of trigger, message or level.
        same_identity(*old(self), *final(self)),
```

</details>

### Invariants

<details>
<summary>Resolving an alert makes it Resolved, from every status.</summary>

```mermaid
stateDiagram-v2
  Active --> Resolved
  Acknowledged --> Resolved
  Resolved --> Resolved
```

**Caption:** Every status goes to Resolved.

**Formal spec**

[`src/models/alert.rs:92-100`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L92-L100)

```rust
pub fn resolve(&mut self)
    ensures
        // Resolving an alert makes it Resolved, from every status.
        final(self).status is Resolved,
        final(self).acknowledged_at == old(self).acknowledged_at,
        same_identity(*old(self), *final(self)),
```

**Tests**

<details>
<summary>Scenario: An Active alert becomes Resolved</summary>

```gherkin
@test @proved @spot_resolve_active
Scenario: An Active alert becomes Resolved
  Given an Active alert
  When  resolve runs
  Then  the status is Resolved
```

</details>

<details>
<summary>Scenario: A Resolved alert stays Resolved</summary>

```gherkin
@test @proved @spot_resolve_resolved
Scenario: A Resolved alert stays Resolved
  Given a Resolved alert
  When  resolve runs
  Then  the status is Resolved
```

</details>

<details>
<summary>Scenario: An Acknowledged alert cannot stay Acknowledged</summary>

```gherkin
@test @refuted @refute_resolve_keeps_acknowledged
Scenario: An Acknowledged alert cannot stay Acknowledged
  Given an Acknowledged alert
  When  resolve runs
  Then  the contract rejects the status Acknowledged
```

</details>

Still open: may an Active alert become Resolved without an acknowledgement? Until someone answers, the plan assumes yes.

</details>

<details>
<summary>Resolving keeps the time of acknowledgement as it was.</summary>

```mermaid
flowchart LR
  A["Acknowledged at t"] -->|resolve| B["Resolved, acknowledged at t"]
  C["Active, no time"] -->|resolve| D["Resolved, no time"]
```

**Caption:** Resolve neither sets nor clears the acknowledgement time.

**Formal spec**

[`src/models/alert.rs:92-100`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L92-L100)

```rust
pub fn resolve(&mut self)
    ensures
        final(self).status is Resolved,
        // Resolving keeps the time of acknowledgement as it was.
        final(self).acknowledged_at == old(self).acknowledged_at,
        same_identity(*old(self), *final(self)),
```

**Tests**

<details>
<summary>Scenario: An acknowledged alert keeps the same time after resolve</summary>

```gherkin
@test @proved @spot_resolve_keeps_ack_time
Scenario: An acknowledged alert keeps the same time after resolve
  Given an Acknowledged alert with acknowledgement time t
  When  resolve runs
  Then  the acknowledgement time is t
```

</details>

<details>
<summary>Scenario: Resolve cannot replace the acknowledgement time</summary>

```gherkin
@test @refuted @refute_resolve_replaces_ack_time
Scenario: Resolve cannot replace the acknowledgement time
  Given an Acknowledged alert with acknowledgement time t
  When  resolve runs
  Then  the contract rejects any time other than t
```

</details>

<details>
<summary>Scenario: An Active alert has no acknowledgement time after resolve</summary>

```gherkin
@test @proved @spot_resolve_active_no_time
Scenario: An Active alert has no acknowledgement time after resolve
  Given an Active alert with no acknowledgement time
  When  resolve runs
  Then  there is no acknowledgement time
```

</details>

<details>
<summary>Scenario: Resolve cannot clear the acknowledgement time</summary>

```gherkin
@test @refuted @refute_resolve_clears_ack_time
Scenario: Resolve cannot clear the acknowledgement time
  Given an Acknowledged alert with an acknowledgement time
  When  resolve runs
  Then  the contract rejects no acknowledgement time
```

</details>

Still open: should an alert record when it was resolved? Until someone answers, the plan keeps the code as it is.

</details>

<details>
<summary>Resolving never changes the alert's id, type, links, values, time of trigger, message or level.</summary>

```mermaid
flowchart LR
  A["id, type, links, values, trigger time, message, level"] -->|resolve| B["the same values"]
```

**Caption:** Only the status may change.

**Formal spec**

[`src/models/alert.rs:92-100`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L92-L100)

```rust
pub fn resolve(&mut self)
    ensures
        final(self).status is Resolved,
        final(self).acknowledged_at == old(self).acknowledged_at,
        // Resolving never changes the alert's id, type, links, values, time of trigger, message or level.
        same_identity(*old(self), *final(self)),
```

[`src/models/alert.rs:65-71`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L65-L71)

```rust
/// The alert's id, type, links, values, time of trigger, message and level are the same in a and b.
pub open spec fn same_identity(a: Alert, b: Alert) -> bool {
    a.id == b.id && a.alert_type == b.alert_type && a.incident_id == b.incident_id
        && a.pattern_id == b.pattern_id && a.threshold == b.threshold
        && a.current_value == b.current_value && a.triggered_at == b.triggered_at
        && a.message == b.message && a.severity == b.severity
}
```

**Tests**

<details>
<summary>Scenario: Resolve keeps the alert type</summary>

```gherkin
@test @proved @spot_resolve_keeps_type
Scenario: Resolve keeps the alert type
  Given an Acknowledged ErrorRate alert
  When  resolve runs
  Then  the alert type is ErrorRate
```

</details>

<details>
<summary>Scenario: Resolve cannot change the alert type</summary>

```gherkin
@test @refuted @refute_resolve_changes_type
Scenario: Resolve cannot change the alert type
  Given an ErrorRate alert
  When  resolve runs
  Then  the contract rejects any other alert type
```

</details>

</details>

# Glossary

[Glossary](../../glossary.md)
