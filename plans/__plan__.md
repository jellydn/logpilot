# LogPilot

LogPilot's verification plan: the ring buffer, SimHash deduplication, the incident rule and alert transitions.

[Research](../research/__research__.md) · [Glossary](glossary.md)

## Modules

- [analyzer](analyzer/__plan__.md): Anomaly detection and pattern analysis.
- [buffer](buffer/__plan__.md): In-memory log storage.
- [models](models/__plan__.md): The data types the analyzer stores.
- [pipeline](pipeline/__plan__.md): Log processing: parse, deduplicate, cluster.

## Status

Verus proves all six units in the real code at `847af73`, with run-time checks at the callers for the two preconditions the engineer answered. Two adversaries on other model families could not break the proofs in the same round. The CI job `proofs (Verus)` runs the proof and the trust gate.
