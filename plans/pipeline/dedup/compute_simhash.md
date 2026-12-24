Status: ready to prove

# SimHash Specification

| Author(s) | Tags |
| --- | --- |
| jellydn | `pipeline`, `dedup`, `simhash`, `bits`, `verus` |

# Summary

- **What it does:** Turns a normalized log text into a 64-bit SimHash from the hashes of its words.
- **Entrypoints:**
  - `Deduplicator::compute_simhash(text)` → `compute_simhash`: Returns the 64-bit hash whose bit i is 1 when more than half of the text's word hashes have bit i set.

[Plan](__plan__.md) · [Research](../../../research/pipeline/dedup/compute_simhash.md) · [Proof strategy](../../../research/pipeline/dedup/compute_simhash.md#proof-strategy) · [Glossary](../../glossary.md)

```mermaid
flowchart LR
  N["normalize_content<br/>regex: trusted"] -->|text| C[compute_simhash]
  C -->|text| W["split_words<br/>split_whitespace: trusted"]
  C -->|each word| H["hash_word<br/>DefaultHasher: trusted"]
  C -->|hashes| B[simhash_from_hashes]
  B --> R[64-bit SimHash]
```

**Caption:** Grey boxes are trusted pieces. compute_simhash and its bit counting in simhash_from_hashes are in scope. Splitting into words and hashing each word are trusted.

The text is read as a sequence of characters. The words and their hashes come from two trusted pieces. The function has no effects. Its callers, `find_duplicate` and `add_signature`, stay trusted.

## Decisions

- **The bit counting moves into one helper, `simhash_from_hashes(&[u64]) -> u64`.** `compute_simhash` calls it. Tests can then pin exact bits, because the word hashes are opaque. `compute_simhash` is still specified as itself, and its body is still to be proven. This is an assumed decision.
- **`split_whitespace` and `DefaultHasher` are trusted pieces with small contracts.** Verus has no spec for either. This is an assumed decision.
- Still open: may the spec require a text of at most i32::MAX characters? Each bit counter is an `i32`. Until someone answers, the plan assumes this precondition.
- **May the plan write these contracts into the source files?** The first request said "plan only". **Answer:** Yes, on the branch, with the two reviews. [chat, 23 Dec 03:07 UTC](pdd-chat:pkd814b683?at=2026-12-23T03%3A07%3A59.749Z)
- **Permission to prove:** The engineer asked to prove these plans under the recorded assumptions. The open questions stay open, and any result that depends on them is conditional. [chat, 23 Dec 07:27 UTC](pdd-chat:pk88e4228d?at=2026-12-23T07%3A27%3A03.658Z)

# Entrypoints

## 1. `Deduplicator::compute_simhash(text)` → [`compute_simhash`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L252-L263)

- **Description:** Returns the 64-bit hash whose bit i is 1 when more than half of the text's word hashes have bit i set.

### Formal Spec

<details>
<summary>Formal spec</summary>

[`src/pipeline/dedup.rs:252-263`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L252-L263)

```rust
fn compute_simhash(text: &str) -> (r: u64)
    requires
        // The text has at most i32::MAX characters, so no bit counter can overflow.
        text@.len() <= i32::MAX,
    ensures
        // Bit i of the simhash is 1 exactly when more than half of the text's word hashes have bit i set.
        r == simhash_value(word_hashes(text@), 64),
        // An empty text has SimHash 0.
        text@.len() == 0 ==> r == 0,
```

</details>

### Invariants

<details>
<summary>Bit i of the simhash is 1 exactly when more than half of the text's word hashes have bit i set.</summary>

```mermaid
flowchart LR
  A["hashes 101, 100, 001"] --> B["bit 0: 2 of 3 set"]
  A --> C["bit 1: 0 of 3 set"]
  A --> D["bit 2: 2 of 3 set"]
  B --> R["simhash 101"]
  C --> R
  D --> R
```

**Caption:** Each bit is a vote of the word hashes. A tie gives 0. No words give 0.

**Formal spec**

[`src/pipeline/dedup.rs:252-263`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L252-L263)

```rust
fn compute_simhash(text: &str) -> (r: u64)
    requires
        // The text has at most i32::MAX characters, so no bit counter can overflow.
        text@.len() <= i32::MAX,
    ensures
        // Bit i of the simhash is 1 exactly when more than half of the text's word hashes have bit i set.
        r == simhash_value(word_hashes(text@), 64),
        text@.len() == 0 ==> r == 0,
```

[`src/pipeline/dedup.rs:292-300`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L292-L300)

```rust
fn simhash_from_hashes(hashes: &[u64]) -> (r: u64)
    requires
        hashes@.len() <= i32::MAX,
    ensures
        r == simhash_value(hashes@, 64),
```

[`src/pipeline/dedup.rs:69-120`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L69-L120)

```rust
pub open spec fn ones_at(hashes: Seq<u64>, i: nat) -> nat ...
pub open spec fn majority_bit(hashes: Seq<u64>, i: nat) -> bool { 2 * ones_at(hashes, i) > hashes.len() }
pub open spec fn simhash_value(hashes: Seq<u64>, n: nat) -> nat ...
pub uninterp spec fn words_of(text: Seq<char>) -> Seq<Seq<char>>;
pub uninterp spec fn word_hash(word: Seq<char>) -> u64;
pub open spec fn word_hashes(text: Seq<char>) -> Seq<u64> { words_of(text).map_values(|w: Seq<char>| word_hash(w)) }
```

[`src/pipeline/dedup.rs:404-418`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L404-L418)

```rust
// trusted
fn split_words(text: &str) -> (r: Vec<&str>)
    ensures
        r@.map_values(|w: &str| w@) == words_of(text@),
        words_of(text@).len() <= text@.len(),

// trusted
fn hash_word(word: &str) -> (r: u64)
    ensures
        r == word_hash(word@),
```

**Tests**

<details>
<summary>Scenario: No hashes give SimHash 0</summary>

```gherkin
@test @proved @spot_no_hashes_is_zero
Scenario: No hashes give SimHash 0
  Given no hashes
  When  simhash_from_hashes runs
  Then  the result is 0
```

</details>

<details>
<summary>Scenario: Hashes 101, 100 and 001 give 101</summary>

```gherkin
@test @proved @spot_majority_of_three
Scenario: Hashes 101, 100 and 001 give 101
  Given the hashes 0b101, 0b100 and 0b001
  When  simhash_from_hashes runs
  Then  the result is 0b101
```

</details>

<details>
<summary>Scenario: Hashes 1 and 0 tie and give 0</summary>

```gherkin
@test @proved @spot_tie_gives_zero
Scenario: Hashes 1 and 0 tie and give 0
  Given the hashes 1 and 0
  When  simhash_from_hashes runs
  Then  the result is 0
```

</details>

<details>
<summary>Scenario: One hash u64::MAX gives u64::MAX</summary>

```gherkin
@test @proved @spot_one_hash_is_itself
Scenario: One hash u64::MAX gives u64::MAX
  Given the hash u64::MAX alone
  When  simhash_from_hashes runs
  Then  the result is u64::MAX
```

</details>

<details>
<summary>Scenario: A tie cannot set the bit</summary>

```gherkin
@test @refuted @refute_tie_sets_bit
Scenario: A tie cannot set the bit
  Given the hashes 1 and 0
  When  simhash_from_hashes runs
  Then  the contract rejects the result 1
```

</details>

<details>
<summary>Scenario: A majority bit cannot be dropped</summary>

```gherkin
@test @refuted @refute_majority_drops_bit
Scenario: A majority bit cannot be dropped
  Given the hashes 0b101, 0b100 and 0b001
  When  simhash_from_hashes runs
  Then  the contract rejects the result 0b100
```

</details>

Still open: may the spec require a text of at most i32::MAX characters? Until someone answers, the plan assumes this precondition, and its callers are not proven to meet it.

</details>

<details>
<summary>An empty text has SimHash 0.</summary>

```mermaid
flowchart LR
  A["text = empty"] --> B["no words"] --> C["SimHash 0"]
```

**Caption:** With no words, no hash votes for any bit. The proof gets no words from the trusted split_words contract.

**Formal spec**

[`src/pipeline/dedup.rs:252-263`](https://github.com/jellydn/logpilot/blob/9dc7aca/src/pipeline/dedup.rs#L252-L263)

```rust
fn compute_simhash(text: &str) -> (r: u64)
    requires
        // The text has at most i32::MAX characters, so no bit counter can overflow.
        text@.len() <= i32::MAX,
    ensures
        r == simhash_value(word_hashes(text@), 64),
        // An empty text has SimHash 0.
        text@.len() == 0 ==> r == 0,
```

**Tests**

<details>
<summary>Scenario: An empty text has SimHash 0</summary>

```gherkin
@test @proved @spot_empty_text_is_zero
Scenario: An empty text has SimHash 0
  Given the empty text
  When  compute_simhash runs
  Then  the result is 0
```

</details>

<details>
<summary>Scenario: An empty text cannot have SimHash 1</summary>

```gherkin
@test @refuted @refute_empty_text_nonzero
Scenario: An empty text cannot have SimHash 1
  Given the empty text
  When  compute_simhash runs
  Then  the contract rejects the result 1
```

</details>

</details>

# Glossary

[Glossary](../../glossary.md)
