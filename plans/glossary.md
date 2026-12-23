# Glossary

<details>
<summary>Glossary</summary>

Shared vocabulary for humans and agents.

## Logs and patterns

**Log entry**:
One captured line from a tmux pane, with its level, time and pane. Verus sees its fields through a transparent type spec.
_Avoid_: record, line object

**Ring buffer**:
The in-memory list of recent **log entries** for one pane, with a fixed **capacity**. It drops the oldest entry when it is full.
_Avoid_: queue, cache

**Capacity**:
The most **log entries** a **ring buffer** may hold.

**Severity**:
The level of a **log entry**: Trace, Debug, Info, Warn, Error, Fatal or Unknown.
_Avoid_: priority

**severe**:
A **severity** is severe when it is Error or Fatal. `Unknown` is not severe.

**Incident**:
A record that a failure needs attention. The **incident rule** decides when one opens.

**Incident rule**:
`should_open_incident`: decides that a recurring pattern should open an **incident**, and so should the first sighting of a **severe** pattern. The caller stores the decision.

## Deduplication

**SimHash**:
A 64-bit hash of a text. Bit i is 1 when more than half of the text's **word hashes** have bit i set.

**Word hash**:
The 64-bit value that `DefaultHasher` gives one word. In the spec it is `word_hash`, a function Verus cannot see.

**words_of**:
The words that `str::split_whitespace` finds in a text, in order. Verus cannot see it.

**majority bit**:
`majority_bit(hashes, i)`: true when more than half of the hashes have bit i set. A tie is false.

**Hamming distance**:
The number of bit places where two 64-bit hashes differ. In the spec it is **differing_bits**`(a, b, 64)`.

**bit_set**:
`bit_set(x, i)`: true when bit i of x is 1, counting from the lowest bit.

**differing_bits**:
`differing_bits(a, b, n)`: the number of bit places below n where a and b differ.

**ones_at**:
`ones_at(hashes, i)`: the number of hashes that have bit i set.

**simhash_value**:
`simhash_value(hashes, n)`: the number whose bits below n are the **majority bits** of the hashes. Its other bits are 0.

**word_hash**:
The spec name of a **word hash**.

**word_hashes**:
`word_hashes(text)`: the **word_hash** of each word in **words_of**`(text)`, in the same order.

## Alerts

**Alert**:
A notice that a rule fired. Its **alert status** is Active, Acknowledged or Resolved.

**Alert status**:
Where an **alert** is in its life: Active, then Acknowledged, then Resolved. Resolved is the last status.

**Acknowledge**:
A person marks an Active **alert** as seen. It records the time.

**same_identity**:
`same_identity(a, b)`: alerts a and b have the same id, type, incident and pattern links, threshold, current value, trigger time, message and level.

**Resolve**:
A person marks an **alert** as done, from any status.

## Checking

**Invariant**:
A rule about what the code does that must hold in every case, checked by its **tests** and, where the tools allow, by a **formal spec** or **formal model**.
_Avoid_: property, guarantee, promise

**Test**:
One concrete example of an **invariant**, with real values, checked against a **formal spec**, a **formal model**, or the running app.
_Avoid_: SPOT

**Formal spec**:
The contract written on the code itself and proven against it.

**Formal model**:
A description of the code's behaviour in a modelling language, checked in place of the code.

**Planning stub**:
A function with its contract and `#[verifier::external_body]`. Verus trusts the body until the prover removes the attribute and proves it.

## Relationships

- A **ring buffer** holds zero or more **log entries**, at most its **capacity**.
- The **incident rule** uses **severe** to read a **severity**.
- A **SimHash** comes from the **word hashes** of the text's **words_of**.
- Two **SimHashes** are similar when their **Hamming distance** is 3 or less.
- An **alert** moves by **acknowledge** and **resolve**.

## Flagged ambiguities

- "len <= capacity" was asked for every buffer. Settled for now: it holds only when the **capacity** is 1 or more. A buffer with capacity 0 holds 1 entry after a push.
- "oldest evicted first" means the first entry of the buffer goes, never another one.

## Trusted Computing Base

**`str::split_whitespace` and `collect`** *(assumed)*:
They give the words of the text in order, and never more words than characters. `test_split_words_counts` checks both, also with Unicode whitespace. → [`src/pipeline/dedup.rs:183-188`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/pipeline/dedup.rs#L183-L188)

**`DefaultHasher`** *(assumed)*:
It gives one fixed hash for each word. → [`src/pipeline/dedup.rs:193-197`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/pipeline/dedup.rs#L193-L197)

**`chrono::Utc::now`** *(assumed)*:
It returns a time. The proofs need nothing more, so they do not know which time it is. → [`src/verus_specs.rs:54-55`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/verus_specs.rs#L54-L55)

**`Uuid`** *(assumed)*:
Verus sees it as an opaque type. No proof reads inside an id. → [`src/verus_specs.rs:13-16`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/verus_specs.rs#L13-L16)

**`Utc` and `DateTime<Utc>`** *(assumed)*:
Verus sees them as opaque types. No proof reads or orders a time. Two no-method trait specs of chrono's `TimeZone` and `Offset` let Verus name `DateTime<Tz>`. → [`src/verus_specs.rs:18-40`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/verus_specs.rs#L18-L40)

**`Severity`** *(assumed)*:
Verus sees its seven variants through a transparent type spec, because the enum stays outside `verus!` for its serde derives. → [`src/verus_specs.rs:9-11`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/verus_specs.rs#L9-L11)

**`Alert`, `AlertStatus` and `AlertType`** *(assumed)*:
Verus sees their fields and variants through transparent type specs, because they stay outside `verus!` for their serde derives. → [`src/verus_specs.rs:42-52`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/verus_specs.rs#L42-L52)

**`LogEntry`** *(assumed)*:
Verus sees its fields through a transparent type spec, so the ring buffer tests can read `sequence`. No production entrypoint contract reads inside a log entry. → [`src/verus_specs.rs:57-59`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/verus_specs.rs#L57-L59)

**`Deduplicator`** *(assumed)*:
Verus sees it as an opaque type. No proof reads its maps, queue or clock. → [`src/verus_specs.rs:61-64`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/verus_specs.rs#L61-L64)

**`Display` and `Default` impls** *(assumed)*:
`Display` on `Severity`, `AlertType` and `AlertStatus` writes fixed names. `Default` on `RingBuffer` calls the verified `new(10000, 30)`. The other `Default` impls call plain `new` functions. No proof calls them. → [`src/buffer/ring.rs:177-178`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/buffer/ring.rs#L177-L178)

**Test helpers `entry`, `alert` and `same_time`** *(assumed)*:
`entry` builds a log entry with the given sequence. `alert` builds an ErrorRate alert with the given status, and with or without an acknowledgement time. `same_time` is Option's and chrono's own `==`. Every test run executes them. → [`src/models/alert.rs:209-213`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/models/alert.rs#L209-L213)

**Planning stubs** *(assumed)*:
Each in-scope body is `external_body` until the prover removes the attribute and proves it. Nothing is proven yet. → [`src/buffer/ring.rs:51-55`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/buffer/ring.rs#L51-L55)

**Callers that use regex, async or DashMap** *(assumed)*:
`PatternTracker::track`, `find_duplicate`, `add_signature` and `AlertEngine` stay plain Rust. No proof shows that they meet the preconditions. → [`src/analyzer/patterns.rs:110-111`](https://github.com/jellydn/logpilot/blob/c143496376275843018d755623e733344dc83368/src/analyzer/patterns.rs#L110-L111)

</details>
