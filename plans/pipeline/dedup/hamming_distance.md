Status: ready to prove

# Hamming Distance Specification

| Author(s) | Tags |
| --- | --- |
| jellydn | `pipeline`, `dedup`, `simhash`, `bits`, `verus` |

# Summary

- **What it does:** Counts how many bits differ between two 64-bit SimHashes.
- **Entrypoints:**
  - `Deduplicator::hamming_distance(a, b)` → `hamming_distance`: Returns the number of the 64 bit places where the two hashes differ.

[Plan](__plan__.md) · [Research](../../../research/pipeline/dedup/hamming_distance.md) · [Proof strategy](../../../research/pipeline/dedup/hamming_distance.md#proof-strategy) · [Glossary](../../glossary.md)

```mermaid
flowchart LR
  F["find_duplicate<br/>regex: trusted"] -->|new hash, known hash| H[hamming_distance]
  H -->|"distance <= 3"| D[duplicate]
  H -->|"distance > 3"| N[not a duplicate]
```

**Caption:** find_duplicate compares each known hash with the new one. Only hamming_distance is in scope. find_duplicate stays trusted, because it uses regex.

The function has no preconditions and no effects. It uses `u64::count_ones`, which vstd specifies.

## Decisions

- **The spec counts differing bits place by place.** It does not restate `count_ones(a ^ b)`, so the proof must connect the two. This is an assumed decision.
- **`Deduplicator` is an opaque type to Verus.** Its fields hold maps, a queue and a clock, and no proof reads them. This is an assumed decision.
- **May the plan write these contracts into the source files?** The first request said "plan only". **Answer:** Yes, on the branch, with the two reviews. [chat, 23 Dec 03:07 UTC](pdd-chat:pkd814b683?at=2026-12-23T03%3A07%3A59.749Z)
- **Permission to prove:** The engineer asked to prove these plans under the recorded assumptions. The open questions stay open, and any result that depends on them is conditional. [chat, 23 Dec 07:27 UTC](pdd-chat:pk88e4228d?at=2026-12-23T07%3A27%3A03.658Z)

# Entrypoints

## 1. `Deduplicator::hamming_distance(a, b)` → [`hamming_distance`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L428-L432)

- **Description:** Returns the number of the 64 bit places where the two hashes differ.

### Formal Spec

<details>
<summary>Formal spec</summary>

[`src/pipeline/dedup.rs:428-432`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L428-L432)

```rust
fn hamming_distance(a: u64, b: u64) -> (r: u32)
    ensures
        // The distance is the number of the 64 bit places where the two hashes differ.
        r == differing_bits(a, b, 64),
```

</details>

### Invariants

<details>
<summary>The distance is the number of the 64 bit places where the two hashes differ.</summary>

```mermaid
flowchart LR
  A["a = 1011"] --> X["differ at bits 1 and 3"]
  B["b = 0001"] --> X
  X --> R["distance 2"]
```

**Caption:** Each bit place counts once when the two bits differ. The result is between 0 and 64.

**Formal spec**

[`src/pipeline/dedup.rs:428-432`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L428-L432)

```rust
fn hamming_distance(a: u64, b: u64) -> (r: u32)
    ensures
        // The distance is the number of the 64 bit places where the two hashes differ.
        r == differing_bits(a, b, 64),
```

[`src/pipeline/dedup.rs:49-67`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L49-L67)

```rust
pub open spec fn bit_set(x: u64, i: nat) -> bool { (x >> (i as u64)) & 1u64 == 1u64 }

pub open spec fn differing_bits(a: u64, b: u64, n: nat) -> nat
    decreases n,
{
    if n == 0 { 0 } else {
        differing_bits(a, b, (n - 1) as nat)
            + if bit_set(a, (n - 1) as nat) != bit_set(b, (n - 1) as nat) { 1nat } else { 0nat }
    }
}
```

**Tests**

<details>
<summary>Scenario: Two equal hashes have distance 0</summary>

```gherkin
@test @proved @spot_equal_hashes_zero
Scenario: Two equal hashes have distance 0
  Given a is 0 and b is 0
  When  hamming_distance runs
  Then  the result is 0
```

</details>

<details>
<summary>Scenario: 1011 and 0001 have distance 2</summary>

```gherkin
@test @proved @spot_two_bits_differ
Scenario: 1011 and 0001 have distance 2
  Given a is 0b1011 and b is 0b0001
  When  hamming_distance runs
  Then  the result is 2
```

</details>

<details>
<summary>Scenario: 0 and u64::MAX have distance 64</summary>

```gherkin
@test @proved @spot_all_bits_differ
Scenario: 0 and u64::MAX have distance 64
  Given a is 0 and b is u64::MAX
  When  hamming_distance runs
  Then  the result is 64
```

</details>

<details>
<summary>Scenario: Only the top bit differs</summary>

```gherkin
@test @proved @spot_top_bit_counts
Scenario: Only the top bit differs
  Given a is 1 << 63 and b is 0
  When  hamming_distance runs
  Then  the result is 1
```

</details>

<details>
<summary>Scenario: 1011 and 0001 cannot have distance 3</summary>

```gherkin
@test @refuted @refute_two_bits_is_three
Scenario: 1011 and 0001 cannot have distance 3
  Given a is 0b1011 and b is 0b0001
  When  hamming_distance runs
  Then  the contract rejects the result 3
```

</details>

<details>
<summary>Scenario: Two equal hashes cannot have distance 1</summary>

```gherkin
@test @refuted @refute_equal_is_one
Scenario: Two equal hashes cannot have distance 1
  Given a is 5 and b is 5
  When  hamming_distance runs
  Then  the contract rejects the result 1
```

</details>

</details>

# Glossary

[Glossary](../../glossary.md)
