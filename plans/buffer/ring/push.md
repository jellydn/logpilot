Status: ready to prove

# Ring Buffer Push Specification

| Author(s) | Tags |
| --- | --- |
| jellydn | `buffer`, `ring-buffer`, `eviction`, `verus` |

# Summary

- **What it does:** Adds one log entry to a pane's buffer and drops the oldest entry when the buffer is full.
- **Entrypoints:**
  - `RingBuffer::push(entry)` → `push`: Adds the entry at the end, and first drops the oldest entry when the buffer is full.

[Plan](__plan__.md) · [Research](../../../research/buffer/ring/push.md) · [Proof strategy](../../../research/buffer/ring/push.md#proof-strategy) · [Glossary](../../glossary.md)

```mermaid
flowchart LR
  M["BufferManager<br/>plain Rust, not proven"] -->|entry| P[RingBuffer::push]
  P -->|full| D[pop_front: oldest out]
  D --> E[push_back: entry in]
  P -->|room| E
```

**Caption:** The manager calls push for each captured line. Push is in scope. The VecDeque calls use the specs that vstd gives. The manager stays plain Rust and is not proven to meet the preconditions.

The buffer is read as `entries_spec()`, the sequence of its entries, oldest first. `capacity_spec()` and `retention_spec()` read its settings, because Verus refuses private fields in a public contract. No contract reads inside an entry. Push does not read the time or the retention setting, and `cleanup` is out of scope.

## Decisions

- **`RingBuffer` goes inside `verus!` where it is.** Its fields are `usize`, `VecDeque<LogEntry>` and `u32`, and vstd has specs for `len`, `pop_front` and `push_back`. A transparent type spec gives Verus the fields of `LogEntry`, so the tests can read `sequence`. This is an assumed decision.
- Still open: should a buffer with capacity 0 be refused, raised to 1, or keep nothing? Today `push` on such a buffer leaves 1 entry. Until someone answers, the plan assumes push requires a capacity of 1 or more, and `RingBuffer::new` requires it too, so the requirement sits where a buffer is made. Both makers of a buffer, `Default` and `BufferManager`, are outside `verus!`, so nothing checks them.
- **May the plan write these contracts into the source files?** The first request said "plan only". **Answer:** Yes, on the branch, with the two reviews. [chat, 23 Dec 03:07 UTC](pdd-chat:pkd814b683?at=2026-12-23T03%3A07%3A59.749Z)
- **Permission to prove:** The engineer asked to prove these plans under the recorded assumptions. The open questions stay open, and any result that depends on them is conditional. [chat, 23 Dec 07:27 UTC](pdd-chat:pk88e4228d?at=2026-12-23T07%3A27%3A03.658Z)

# Entrypoints

## 1. `RingBuffer::push(entry)` → [`push`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/buffer/ring.rs#L51-L67)

- **Description:** Adds the entry at the end, and first drops the oldest entry when the buffer is full.

### Formal Spec

<details>
<summary>Formal spec</summary>

[`src/buffer/ring.rs:51-67`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/buffer/ring.rs#L51-L67)

```rust
pub fn push(&mut self, entry: LogEntry)
    requires
        // The buffer has room for at least one entry.
        old(self).capacity_spec() > 0,
        // The buffer holds no more entries than its capacity.
        old(self).entries_spec().len() <= old(self).capacity_spec(),
    ensures
        // After a push, the buffer holds no more entries than its capacity.
        final(self).entries_spec().len() <= final(self).capacity_spec(),
        // A full buffer drops its oldest entry first, and the new entry goes at the end.
        old(self).entries_spec().len() == old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().drop_first().push(entry),
        // A buffer with room keeps every entry, and the new entry goes at the end.
        old(self).entries_spec().len() < old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().push(entry),
        // A push never changes the capacity or the retention time.
        final(self).capacity_spec() == old(self).capacity_spec() && final(self).retention_spec() == old(self).retention_spec(),
```

</details>

### Invariants

<details>
<summary>After a push, the buffer holds no more entries than its capacity.</summary>

```mermaid
flowchart LR
  A["capacity 5, 5 entries"] -->|push| B["5 entries"]
  C["capacity 5, 2 entries"] -->|push| D["3 entries"]
```

**Caption:** The count never goes past the capacity. This holds only when the capacity is 1 or more.

**Formal spec**

[`src/buffer/ring.rs:51-67`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/buffer/ring.rs#L51-L67)

```rust
pub fn push(&mut self, entry: LogEntry)
    requires
        // The buffer has room for at least one entry.
        old(self).capacity_spec() > 0,
        // The buffer holds no more entries than its capacity.
        old(self).entries_spec().len() <= old(self).capacity_spec(),
    ensures
        // After a push, the buffer holds no more entries than its capacity.
        final(self).entries_spec().len() <= final(self).capacity_spec(),
        old(self).entries_spec().len() == old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().drop_first().push(entry),
        old(self).entries_spec().len() < old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().push(entry),
        final(self).capacity_spec() == old(self).capacity_spec() && final(self).retention_spec() == old(self).retention_spec(),
```

**Tests**

<details>
<summary>Scenario: Three pushes into a buffer of two leave two entries</summary>

```gherkin
@test @proved @spot_push_full_stays_at_capacity
Scenario: Three pushes into a buffer of two leave two entries
  Given an empty buffer with capacity 2
  When  push runs with entries 1, 2 and 3
  Then  the buffer holds 2 entries
```

</details>

<details>
<summary>Scenario: A full buffer cannot grow past its capacity</summary>

```gherkin
@test @refuted @refute_push_full_grows
Scenario: A full buffer cannot grow past its capacity
  Given an empty buffer with capacity 2
  When  push runs with entries 1, 2 and 3
  Then  the contract rejects a count of 3
```

</details>

Still open: what must a buffer with capacity 0 do? Until someone answers, the plan assumes push requires a capacity of 1 or more.

</details>

<details>
<summary>A full buffer drops its oldest entry first, and the new entry goes at the end.</summary>

```mermaid
flowchart LR
  A["[a, b], capacity 2"] -->|push c| B["[b, c]"]
```

**Caption:** Entry a was first in, so it goes first. The order of the others stays the same.

**Formal spec**

[`src/buffer/ring.rs:51-67`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/buffer/ring.rs#L51-L67)

```rust
pub fn push(&mut self, entry: LogEntry)
    requires
        // The buffer has room for at least one entry.
        old(self).capacity_spec() > 0,
        // The buffer holds no more entries than its capacity.
        old(self).entries_spec().len() <= old(self).capacity_spec(),
    ensures
        final(self).entries_spec().len() <= final(self).capacity_spec(),
        // A full buffer drops its oldest entry first, and the new entry goes at the end.
        old(self).entries_spec().len() == old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().drop_first().push(entry),
        old(self).entries_spec().len() < old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().push(entry),
        final(self).capacity_spec() == old(self).capacity_spec() && final(self).retention_spec() == old(self).retention_spec(),
```

**Tests**

<details>
<summary>Scenario: A full buffer of 1 and 2 gets 3 and holds 2 then 3</summary>

```gherkin
@test @proved @spot_full_drops_oldest
Scenario: A full buffer of 1 and 2 gets 3 and holds 2 then 3
  Given a buffer with capacity 2 that holds entries 1 then 2
  When  push runs with entry 3
  Then  the buffer holds entries 2 then 3
```

</details>

<details>
<summary>Scenario: A full buffer cannot drop its newest entry</summary>

```gherkin
@test @refuted @refute_full_drops_newest
Scenario: A full buffer cannot drop its newest entry
  Given a buffer with capacity 2 that holds entries 1 then 2
  When  push runs with entry 3
  Then  the contract rejects entries 1 then 3
```

</details>

</details>

<details>
<summary>A buffer with room keeps every entry, and the new entry goes at the end.</summary>

```mermaid
flowchart LR
  A["[a], capacity 3"] -->|push b| B["[a, b]"]
```

**Caption:** Nothing is dropped while the buffer has room.

**Formal spec**

[`src/buffer/ring.rs:51-67`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/buffer/ring.rs#L51-L67)

```rust
pub fn push(&mut self, entry: LogEntry)
    requires
        // The buffer has room for at least one entry.
        old(self).capacity_spec() > 0,
        // The buffer holds no more entries than its capacity.
        old(self).entries_spec().len() <= old(self).capacity_spec(),
    ensures
        final(self).entries_spec().len() <= final(self).capacity_spec(),
        old(self).entries_spec().len() == old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().drop_first().push(entry),
        // A buffer with room keeps every entry, and the new entry goes at the end.
        old(self).entries_spec().len() < old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().push(entry),
        final(self).capacity_spec() == old(self).capacity_spec() && final(self).retention_spec() == old(self).retention_spec(),
```

**Tests**

<details>
<summary>Scenario: A buffer of 1 with room gets 2 and holds 1 then 2</summary>

```gherkin
@test @proved @spot_room_keeps_all
Scenario: A buffer of 1 with room gets 2 and holds 1 then 2
  Given a buffer with capacity 3 that holds entry 1
  When  push runs with entry 2
  Then  the buffer holds entries 1 then 2
```

</details>

<details>
<summary>Scenario: A buffer with room cannot drop an entry</summary>

```gherkin
@test @refuted @refute_room_drops_oldest
Scenario: A buffer with room cannot drop an entry
  Given a buffer with capacity 3 that holds entry 1
  When  push runs with entry 2
  Then  the contract rejects a buffer of 1 entry
```

</details>

</details>

<details>
<summary>A push never changes the capacity or the retention time.</summary>

```mermaid
flowchart LR
  A["capacity 5, retention 30 min"] -->|push| B["capacity 5, retention 30 min"]
```

**Caption:** Only the entries change.

**Formal spec**

[`src/buffer/ring.rs:51-67`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/buffer/ring.rs#L51-L67)

```rust
pub fn push(&mut self, entry: LogEntry)
    requires
        // The buffer has room for at least one entry.
        old(self).capacity_spec() > 0,
        // The buffer holds no more entries than its capacity.
        old(self).entries_spec().len() <= old(self).capacity_spec(),
    ensures
        final(self).entries_spec().len() <= final(self).capacity_spec(),
        old(self).entries_spec().len() == old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().drop_first().push(entry),
        old(self).entries_spec().len() < old(self).capacity_spec() ==> final(self).entries_spec() == old(self).entries_spec().push(entry),
        // A push never changes the capacity or the retention time.
        final(self).capacity_spec() == old(self).capacity_spec() && final(self).retention_spec() == old(self).retention_spec(),
```

**Tests**

<details>
<summary>Scenario: A push keeps capacity 5 and retention 30 minutes</summary>

```gherkin
@test @proved @spot_push_keeps_settings
Scenario: A push keeps capacity 5 and retention 30 minutes
  Given an empty buffer with capacity 5 and retention 30 minutes
  When  push runs once
  Then  the capacity is 5 and the retention is 30 minutes
```

</details>

<details>
<summary>Scenario: A push cannot change the capacity</summary>

```gherkin
@test @refuted @refute_push_changes_capacity
Scenario: A push cannot change the capacity
  Given an empty buffer with capacity 5
  When  push runs once
  Then  the contract rejects a capacity of 6
```

</details>

</details>

# Glossary

[Glossary](../../glossary.md)
