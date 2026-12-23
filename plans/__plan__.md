# LogPilot

LogPilot's verification plan: the ring buffer, SimHash deduplication, the incident rule and alert transitions.

[Research](../research/__research__.md) · [Glossary](glossary.md)

## Modules

- [analyzer](analyzer/__plan__.md): Anomaly detection and pattern analysis.
- [buffer](buffer/__plan__.md): In-memory log storage.
- [models](models/__plan__.md): The data types the analyzer stores.
- [pipeline](pipeline/__plan__.md): Log processing: parse, deduplicate, cluster.

## Status

Every plan is ready to prove. The contracts and tests are in the source, and Verus checks them. Two independent reviewers approved them in the same round. Every body is still a planning stub, so nothing is proven. Ready to prove is not permission to prove.
