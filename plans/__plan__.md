# LogPilot

LogPilot's verification plan: the ring buffer, SimHash deduplication, the incident rule and alert transitions.

[Research](../research/__research__.md) · [Glossary](glossary.md)

## Modules

- [analyzer](analyzer/__plan__.md): Anomaly detection and pattern analysis.
- [buffer](buffer/__plan__.md): In-memory log storage.
- [models](models/__plan__.md): The data types the analyzer stores.
- [pipeline](pipeline/__plan__.md): Log processing: parse, deduplicate, cluster.

## Status

Every plan is a draft. The contracts and tests are in the source, and Verus checks them. Every body is still a planning stub, so nothing is proven. Independent review is in progress.
