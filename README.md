# Blueprint Compiler

This repository contains the seed context and the implemented M0 trusted-source compiler for
**Blueprint Compiler**.

Blueprint Compiler is a Codex-specific project system that converts human knowledge and desired outcomes into:

```text
semantic terms
→ proof obligations
→ invariants
→ decision states
→ architecture consequences
→ bounded implementation actions
→ deterministic validation
→ accepted Git state
```

It is not Tattoo AI OS. Tattoo AI OS is the first serious product to be designed and built with it.

## M0 commands

```sh
cargo run -p blueprint-cli -- init
cargo run -p blueprint-cli -- term validate
cargo run -p blueprint-cli -- goal add --help
cargo run -p blueprint-cli -- goal compile
cargo run -p blueprint-cli -- compile
```

The authoritative project source is under `.blueprint/`. `compile` emits compact canonical
JSON. Its `artifact_hash` is SHA-256 over the same canonical payload without the hash field and
includes the compiler version.

Goal readiness and semantic closure are independent. M0 may emit `implementation_ready`, but
its closure remains explicitly `inventory_status: incomplete` and `closure_claim: provisional`
until phrase-inventory completeness is deterministically proven.

To prove locked-term immutability, select an accepted baseline terms directory explicitly:

```sh
cargo run -p blueprint-cli -- term validate --against /path/to/accepted/.blueprint/terms
```

The compiled M0 ontology, topology, scoped decisions, and residual holes are in
[`docs/M0-COMPILED-DESIGN.md`](docs/M0-COMPILED-DESIGN.md).
The requirement-by-requirement acceptance evidence is in
[`docs/M0-COMPLETION.md`](docs/M0-COMPLETION.md).
Signed-boundary provenance is defined in
[`docs/releases/blueprint-m0-v0.1.0.md`](docs/releases/blueprint-m0-v0.1.0.md).
`MANIFEST.json` preserves checksums for the original 35-file seed context at Git baseline
`f3f1e95`; the M0 implementation is derived from that baseline and `Cargo.lock` pins its
dependencies.

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

M0 uses no model client, network runtime, database, MCP server, Codex skill, hook, UI, code
generator, or Tattoo AI OS dependency.

## Governing architecture

```text
Git-backed semantic source
        ↓
Rust compiler
        ↓
SQLite graph projection
        ↓
compiled decisions
        ↓
bounded action packets
        ↓
Codex execution
        ↓
deterministic validators
        ↓
accepted Git state
```

SQLite is a future rebuildable projection. It is not implemented in M0. Git-backed semantic
records remain authoritative.

## Important distinction

The compiler has two modes:

- **Expansion:** construct the maximum credible possibility space.
- **Commitment:** select the smallest defensible implementation path supported by evidence.

The blueprint defines possibilities. Evidence earns implementation.
