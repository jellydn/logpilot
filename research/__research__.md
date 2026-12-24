# LogPilot

LogPilot's verification plan: the ring buffer, SimHash deduplication, the incident rule and alert transitions.

[Plan](../plans/__plan__.md)

## Modules

- [analyzer](analyzer/__research__.md): Anomaly detection and pattern analysis.
- [buffer](buffer/__research__.md): In-memory log storage.
- [models](models/__research__.md): The data types the analyzer stores.
- [pipeline](pipeline/__research__.md): Log processing: parse, deduplicate, cluster.

## Shared evidence

These results come from the contracts on branch `pdd/verus-plan`. The tool is Verus 0.2026.11.29.f823b28, from `pdd-kit tool verus knowledge`.

- At the base commit `a4dc6ec`, `pdd-kit tool backend` refused every unit with a parse error it placed at `src/analyzer/patterns.rs:67`, next to the `Entry::Occupied(mut occupied)` match arm at line 66. A real `cargo verus verify` of the crate compiled that file with 0 errors. At `c143496` the same command routes every unit to "verus, in place". It does not ask Verus about a single file, because a file alone cannot build without its crate.
- serde's `Deserialize` derive inside `verus!` fails: "trait serde_core::de::EnumAccess not declared to Verus". The probe was on `Severity`.
- `#[cfg_attr(not(verus_keep_ghost), derive(Serialize, Deserialize))]` on `Severity` fails differently: every other serde struct with a `Severity` field (for example `LogEntry`) then loses `Deserialize` under Verus (`E0277`). So `Severity` must stay outside `verus!`.
- A transparent `#[verifier::external_type_specification] pub struct ExSeverity(crate::models::Severity);` works. A verified `impl Severity { fn is_severe … }` then checks.
- An opaque `external_type_specification` of `Deduplicator` works. A verified `impl Deduplicator` with the SimHash functions then checks.
- At `9dc7aca`, `cargo verus verify --fwd-verus-args-to roots --tests` printed "40 verified, 0 errors" for the library, "71 verified, 0 errors" for the library tests, and 0 errors for every other target. No planning stub is left, so this checks the real bodies.
- `pdd-kit tool verus trust --files <the six files and src/verus_specs.rs>` printed "trust account: justified" at `9dc7aca`, and Verus rejected all 20 refuted tests. The trusted pieces are `split_words`, `hash_word`, `Utc::now`, the type specs in `src/verus_specs.rs`, and the test helpers. It passed only with the mise shims off PATH: with them on, it reports 13 build-environment problems.
- No CI job runs the trust gate yet: `.github/pdd-kit/trust-gate.mjs` does not exist, and `.github/workflows/ci.yml` has no Verus step. The gate is manual for now.
- The shipped binary is built with Rust 1.99 (`rust-toolchain.toml`), and Verus checks with Rust 1.100. Pinning 1.100 would make them the same.
- `chrono::DateTime<Tz>` needs no-method trait specs of chrono's `TimeZone` and `Offset` before Verus takes its opaque type spec. `by (compute)` could not expand vstd's `pow2`, so the SimHash spec uses its own `two_pow`.
- Verus refuses private fields in the contract of a public function, so `RingBuffer` exposes closed spec accessors: `entries_spec`, `capacity_spec` and `retention_spec`.
- Two crate roots needed changes for Verus to run at all. `src/main.rs` declares every module again with `mod analyzer;` and the others, so the binary compiled the same code twice and lacked the vstd import. Using the library (`use logpilot::cli; use logpilot::Result;`) fixed it. `tests/test_mcp_protocol.rs` does not use the library, so it needs `use vstd::prelude::*;`.
- vstd has specs for `VecDeque::len`, `pop_front`, `push_back` and `u64::count_ones` (`nat_count_ones`), and a view of `str` as `Seq<char>`. It has no spec for `str::split_whitespace`.
