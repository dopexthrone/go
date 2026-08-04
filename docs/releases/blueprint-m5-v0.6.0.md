# Blueprint Compiler M5 v0.6.0

M5 seals the repository and architecture compiler on top of signed
`blueprint-m4-v0.5.0`.

## Proven

- deterministic Rust/Cargo repository observation with source-traceable facts;
- canonical, hash-addressed repository indexes and architecture snapshots;
- typed architecture nodes and provenance-bearing relationships;
- deterministic repository change cones for changed paths;
- exact graph queries for architecture nodes affected by a compiled decision;
- M0–M4 tests and artifact boundaries remain reproducible.

The implementation remains file-authoritative. SQLite, networking, model
inference, action packets, and Codex execution are outside M5 scope.

## Release evidence

- parent tag: `blueprint-m4-v0.5.0`;
- package version: `0.6.0`;
- Cargo.lock SHA-256: `8ac29e09182ab8beb8bc10e1b54c6420ef3ccb3671c7990d3b121f14304194f5`;
- workspace test count: 46 passing;
- full workspace tests and clippy with `-D warnings`: passing.
