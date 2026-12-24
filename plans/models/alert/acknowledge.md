Status: ready to prove

# Alert Acknowledge Specification

| Author(s) | Tags |
| --- | --- |
| jellydn | `models`, `alerts`, `state-machine`, `verus` |

# Summary

- **What it does:** Marks an Active alert as seen and records a time.
- **Entrypoints:**
  - `Alert::acknowledge()` → `acknowledge`: Makes an Active alert Acknowledged and records a time, and changes nothing for an alert in another status.

[Plan](__plan__.md) · [Research](../../../research/models/alert/acknowledge.md) · [Proof strategy](../../../research/models/alert/acknowledge.md#proof-strategy) · [Glossary](../../glossary.md)

```mermaid
stateDiagram-v2
  [*] --> Active
  Active --> Acknowledged: acknowledge
  Acknowledged --> Acknowledged: acknowledge, no change
  Resolved --> Resolved: acknowledge, no change
  Active --> Resolved: resolve
  Acknowledged --> Resolved: resolve
```

**Caption:** acknowledge moves only Active to Acknowledged. AlertEngine::acknowledge calls it through DashMap and stays trusted.

The alert is read field by field. The time comes from `Utc::now`, a trusted piece. No other field changes.

## Decisions

- **`Alert`, `AlertStatus` and `AlertType` stay outside `verus!`.** Verus refuses their serde derives. Transparent type specs in `src/verus_specs.rs` give Verus their fields and variants. `Uuid` and `DateTime<Utc>` are opaque types. This is an assumed decision.
- **The spec does not say which time is recorded.** `Utc::now` is trusted and its contract says only that it returns a time. So the contract also accepts, for example, the trigger time. This is an assumed decision.
- **May the plan write these contracts into the source files?** The first request said "plan only". **Answer:** Yes, on the branch, with the two reviews. [chat, 23 Dec 03:07 UTC](pdd-chat:pkd814b683?at=2026-12-23T03%3A07%3A59.749Z)
- **Permission to prove:** The engineer asked to prove these plans under the recorded assumptions. The open questions stay open, and any result that depends on them is conditional. [chat, 23 Dec 07:27 UTC](pdd-chat:pk88e4228d?at=2026-12-23T07%3A27%3A03.658Z)

# Entrypoints

## 1. `Alert::acknowledge()` → [`acknowledge`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L74-L83)

- **Description:** Makes an Active alert Acknowledged and records a time, and changes nothing for an alert in another status.

### Formal Spec

<details>
<summary>Formal spec</summary>

[`src/models/alert.rs:74-83`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L74-L83)

```rust
pub fn acknowledge(&mut self)
    ensures
        // Acknowledging an Active alert makes it Acknowledged and records a time.
        old(self).status is Active ==> (final(self).status is Acknowledged && final(self).acknowledged_at is Some),
        // Acknowledging an alert that is not Active changes nothing.
        !(old(self).status is Active) ==> (final(self).status == old(self).status && final(self).acknowledged_at == old(self).acknowledged_at),
        // Acknowledging never changes the alert's id, type, links, values, time of trigger, message or level.
        same_identity(*old(self), *final(self)),
```

</details>

### Invariants

<details>
<summary>Acknowledging an Active alert makes it Acknowledged and records a time.</summary>

```mermaid
stateDiagram-v2
  Active --> Acknowledged: acknowledge, time recorded
```

**Caption:** This is the one move acknowledge makes.

**Formal spec**

[`src/models/alert.rs:74-83`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L74-L83)

```rust
pub fn acknowledge(&mut self)
    ensures
        // Acknowledging an Active alert makes it Acknowledged and records a time.
        old(self).status is Active ==> (final(self).status is Acknowledged && final(self).acknowledged_at is Some),
        !(old(self).status is Active) ==> (final(self).status == old(self).status && final(self).acknowledged_at == old(self).acknowledged_at),
        same_identity(*old(self), *final(self)),
```

**Tests**

<details>
<summary>Scenario: An Active alert becomes Acknowledged with a time</summary>

```gherkin
@test @proved @spot_ack_active
Scenario: An Active alert becomes Acknowledged with a time
  Given an Active alert with no acknowledgement time
  When  acknowledge runs
  Then  the status is Acknowledged
  And   the acknowledgement time is set
```

</details>

<details>
<summary>Scenario: An Active alert cannot stay Active</summary>

```gherkin
@test @refuted @refute_ack_active_stays_active
Scenario: An Active alert cannot stay Active
  Given an Active alert
  When  acknowledge runs
  Then  the contract rejects the status Active
```

</details>

</details>

<details>
<summary>Acknowledging an alert that is not Active changes nothing.</summary>

```mermaid
stateDiagram-v2
  Acknowledged --> Acknowledged: acknowledge
  Resolved --> Resolved: acknowledge
```

**Caption:** A second acknowledge keeps the first time. A Resolved alert stays Resolved.

**Formal spec**

[`src/models/alert.rs:74-83`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L74-L83)

```rust
pub fn acknowledge(&mut self)
    ensures
        old(self).status is Active ==> (final(self).status is Acknowledged && final(self).acknowledged_at is Some),
        // Acknowledging an alert that is not Active changes nothing.
        !(old(self).status is Active) ==> (final(self).status == old(self).status && final(self).acknowledged_at == old(self).acknowledged_at),
        same_identity(*old(self), *final(self)),
```

**Tests**

<details>
<summary>Scenario: A Resolved alert stays Resolved with no time</summary>

```gherkin
@test @proved @spot_ack_resolved_no_change
Scenario: A Resolved alert stays Resolved with no time
  Given a Resolved alert with no acknowledgement time
  When  acknowledge runs
  Then  the status is Resolved
  And   there is no acknowledgement time
```

</details>

<details>
<summary>Scenario: A second acknowledge keeps the same time</summary>

```gherkin
@test @proved @spot_ack_twice_keeps_time
Scenario: A second acknowledge keeps the same time
  Given an Acknowledged alert with acknowledgement time t
  When  acknowledge runs again
  Then  the status is Acknowledged
  And   the acknowledgement time is t
```

</details>

<details>
<summary>Scenario: A second acknowledge cannot replace the time</summary>

```gherkin
@test @refuted @refute_ack_twice_replaces_time
Scenario: A second acknowledge cannot replace the time
  Given an Acknowledged alert with acknowledgement time t
  When  acknowledge runs again
  Then  the contract rejects any time other than t
```

</details>

<details>
<summary>Scenario: A Resolved alert cannot become Acknowledged</summary>

```gherkin
@test @refuted @refute_ack_reopens_resolved
Scenario: A Resolved alert cannot become Acknowledged
  Given a Resolved alert
  When  acknowledge runs
  Then  the contract rejects the status Acknowledged
```

</details>

</details>

<details>
<summary>Acknowledging never changes the alert's id, type, links, values, time of trigger, message or level.</summary>

```mermaid
flowchart LR
  A["id, type, links, values, trigger time, message, level"] -->|acknowledge| B["the same values"]
```

**Caption:** Only the status and the acknowledgement time may change.

**Formal spec**

[`src/models/alert.rs:74-83`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/alert.rs#L74-L83)

```rust
pub fn acknowledge(&mut self)
    ensures
        old(self).status is Active ==> (final(self).status is Acknowledged && final(self).acknowledged_at is Some),
        !(old(self).status is Active) ==> (final(self).status == old(self).status && final(self).acknowledged_at == old(self).acknowledged_at),
        // Acknowledging never changes the alert's id, type, links, values, time of trigger, message or level.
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
<summary>Scenario: Acknowledge keeps the alert type</summary>

```gherkin
@test @proved @spot_ack_keeps_type
Scenario: Acknowledge keeps the alert type
  Given an Active ErrorRate alert
  When  acknowledge runs
  Then  the alert type is ErrorRate
```

</details>

<details>
<summary>Scenario: Acknowledge cannot change the alert type</summary>

```gherkin
@test @refuted @refute_ack_changes_type
Scenario: Acknowledge cannot change the alert type
  Given an Active ErrorRate alert
  When  acknowledge runs
  Then  the contract rejects any other alert type
```

</details>

</details>

# Glossary

[Glossary](../../glossary.md)
