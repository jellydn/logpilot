Status: ready to prove

# Incident Rule Specification

| Author(s) | Tags |
| --- | --- |
| jellydn | `analyzer`, `incidents`, `severity`, `verus` |

# Summary

- **What it does:** Decides if one pattern sighting opens an incident.
- **Entrypoints:**
  - `should_open_incident(is_new, is_recurring, severity)` → `should_open_incident`: Returns true when the pattern recurs, or when it is new and its level is Error or Fatal.

[Plan](__plan__.md) · [Research](../../../research/analyzer/patterns/should_open_incident.md) · [Proof strategy](../../../research/analyzer/patterns/should_open_incident.md#proof-strategy) · [Glossary](../../glossary.md)

```mermaid
flowchart LR
  T["PatternTracker::track<br/>async, DashMap: trusted"] -->|is_new, is_recurring, severity| R[should_open_incident]
  R -->|calls| S[Severity::is_severe]
  R -->|true| I[should_create_incident = true]
  R -->|false| N[should_create_incident = false]
```

**Caption:** The tracker gives three plain values to the rule and stores its decision. Only the rule and is_severe are in scope. The tracker stays trusted, because it uses async code and DashMap.

The rule has no preconditions and no effects. It reads only its three arguments. Its one caller is `PatternTracker::track`, which stores the decision.

## Decisions

- **The rule and `is_severe` go inside `verus!` where they are.** The rule takes only plain values, so Verus can prove it in place. This is an assumed decision.
- **`Severity` stays outside `verus!`.** Verus refuses its serde `Deserialize` derive inside `verus!`. A transparent type spec in `src/verus_specs.rs` gives Verus its variants. This is an assumed decision.
- **May the plan write these contracts into the source files?** The first request said "plan only". **Answer:** Yes, on the branch, with the two reviews. [chat, 23 Dec 03:07 UTC](pdd-chat:pkd814b683?at=2026-12-23T03%3A07%3A59.749Z)
- **Permission to prove:** The engineer asked to prove these plans under the recorded assumptions. The open questions stay open, and any result that depends on them is conditional. [chat, 23 Dec 07:27 UTC](pdd-chat:pk88e4228d?at=2026-12-23T07%3A27%3A03.658Z)

# Entrypoints

## 1. `should_open_incident(is_new, is_recurring, severity)` → [`should_open_incident`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/analyzer/patterns.rs#L163-L171)

- **Description:** Returns true when the pattern recurs, or when it is new and its level is Error or Fatal.

### Formal Spec

<details>
<summary>Formal spec</summary>

[`src/analyzer/patterns.rs:163-171`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/analyzer/patterns.rs#L163-L171)

```rust
pub fn should_open_incident(is_new: bool, is_recurring: bool, severity: Severity) -> (r: bool)
    ensures
        // A recurring pattern always opens an incident, at every severity.
        is_recurring ==> r,
        // A pattern that is not recurring opens an incident only when it is new and its level is Error or Fatal.
        !is_recurring ==> (r == (is_new && severe(severity))),
```

</details>

### Invariants

<details>
<summary>A recurring pattern always opens an incident, at every severity.</summary>

```mermaid
flowchart LR
  A[is_recurring = true] --> B[true for Trace, Debug, Info, Warn, Error, Fatal, Unknown]
```

**Caption:** When the pattern recurs, the level does not change the result.

**Formal spec**

[`src/analyzer/patterns.rs:163-171`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/analyzer/patterns.rs#L163-L171)

```rust
pub fn should_open_incident(is_new: bool, is_recurring: bool, severity: Severity) -> (r: bool)
    ensures
        // A recurring pattern always opens an incident, at every severity.
        is_recurring ==> r,
        !is_recurring ==> (r == (is_new && severe(severity))),
```

**Tests**

<details>
<summary>Scenario: A recurring Info pattern opens an incident</summary>

```gherkin
@test @proved @spot_recurring_info_opens
Scenario: A recurring Info pattern opens an incident
  Given is_new is false and is_recurring is true
  And   the level is Info
  When  should_open_incident runs
  Then  the result is true
```

</details>

<details>
<summary>Scenario: A recurring Trace pattern cannot stay closed</summary>

```gherkin
@test @refuted @refute_recurring_trace_closed
Scenario: A recurring Trace pattern cannot stay closed
  Given is_new is false and is_recurring is true
  And   the level is Trace
  When  should_open_incident runs
  Then  the contract rejects the result false
```

</details>

</details>

<details>
<summary>A pattern that is not recurring opens an incident only when it is new and its level is Error or Fatal.</summary>

```mermaid
flowchart TD
  A[not recurring] --> B{new?}
  B -->|no| F1[false, any level]
  B -->|yes| C{Error or Fatal?}
  C -->|yes| T[true]
  C -->|no: Trace, Debug, Info, Warn, Unknown| F2[false]
```

**Caption:** Only the first sighting of a severe line opens an incident. Unknown is not severe.

**Formal spec**

[`src/analyzer/patterns.rs:163-171`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/analyzer/patterns.rs#L163-L171)

```rust
pub fn should_open_incident(is_new: bool, is_recurring: bool, severity: Severity) -> (r: bool)
    ensures
        is_recurring ==> r,
        // A pattern that is not recurring opens an incident only when it is new and its level is Error or Fatal.
        !is_recurring ==> (r == (is_new && severe(severity))),
```

[`src/models/severity.rs:21-32`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/models/severity.rs#L21-L32)

```rust
pub open spec fn severe(s: Severity) -> bool { s is Error || s is Fatal }

pub fn is_severe(self) -> (r: bool)
    ensures
        r == severe(self),
```

**Tests**

<details>
<summary>Scenario: A new Error pattern opens an incident</summary>

```gherkin
@test @proved @spot_new_error_opens
Scenario: A new Error pattern opens an incident
  Given is_new is true and is_recurring is false
  And   the level is Error
  When  should_open_incident runs
  Then  the result is true
```

</details>

<details>
<summary>Scenario: A new Fatal pattern opens an incident</summary>

```gherkin
@test @proved @spot_new_fatal_opens
Scenario: A new Fatal pattern opens an incident
  Given is_new is true and is_recurring is false
  And   the level is Fatal
  When  should_open_incident runs
  Then  the result is true
```

</details>

<details>
<summary>Scenario: A new Warn pattern does not open an incident</summary>

```gherkin
@test @proved @spot_new_warn_stays_closed
Scenario: A new Warn pattern does not open an incident
  Given is_new is true and is_recurring is false
  And   the level is Warn
  When  should_open_incident runs
  Then  the result is false
```

</details>

<details>
<summary>Scenario: A new line with no known level does not open an incident</summary>

```gherkin
@test @proved @spot_new_unknown_stays_closed
Scenario: A new line with no known level does not open an incident
  Given is_new is true and is_recurring is false
  And   the level is Unknown
  When  should_open_incident runs
  Then  the result is false
```

</details>

<details>
<summary>Scenario: A known Fatal pattern does not open a second incident</summary>

```gherkin
@test @proved @spot_known_fatal_stays_closed
Scenario: A known Fatal pattern does not open a second incident
  Given is_new is false and is_recurring is false
  And   the level is Fatal
  When  should_open_incident runs
  Then  the result is false
```

</details>

<details>
<summary>Scenario: A new Unknown line cannot open an incident</summary>

```gherkin
@test @refuted @refute_new_unknown_opens
Scenario: A new Unknown line cannot open an incident
  Given is_new is true and is_recurring is false
  And   the level is Unknown
  When  should_open_incident runs
  Then  the contract rejects the result true
```

</details>

<details>
<summary>Scenario: A known Fatal line that does not recur cannot open an incident</summary>

```gherkin
@test @refuted @refute_known_fatal_opens
Scenario: A known Fatal line that does not recur cannot open an incident
  Given is_new is false and is_recurring is false
  And   the level is Fatal
  When  should_open_incident runs
  Then  the contract rejects the result true
```

</details>

</details>

# Glossary

[Glossary](../../glossary.md)
