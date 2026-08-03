# Blueprint Compiler

This repository contains the seed context, signed M0 trusted-source compiler, and implemented
M1 typed graph and transitive invalidation layer for **Blueprint Compiler**.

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

## M1 commands

```sh
cargo run -p blueprint-cli -- graph compile
cargo run -p blueprint-cli -- graph depends-on --changed blueprint.transitive-invalidation@1
cargo run -p blueprint-cli -- graph unaffected-by --changed blueprint.transitive-invalidation@1
cargo run -p blueprint-cli -- graph tests-for --requirement blueprint.requirement.m1-typed-graph@1
cargo run -p blueprint-cli -- graph invalidate --changed blueprint.transitive-invalidation@1
```

Semantic-term and goal nodes are derived from their canonical M0 records. Other typed nodes and
every addressable edge are explicit under `.blueprint/graph/`. Edge relationship and invalidation
direction are separate: `from_to`, `to_from`, or `none` decides propagation without relying on an
English relationship label.

The selected M1 reference change has this exact cone:

```text
blueprint.transitive-invalidation@1
├── blueprint.goal.m1-typed-graph-invalidation@1
└── blueprint.decision.m1-file-authoritative@1
```

Supplying either dependent as `--target` to `graph invalidate` exercises the stale compilation
gate and returns a nonzero exit. The compiled M1 ontology, topology, invalidation law, and proof
obligations are in [`docs/M1-COMPILED-DESIGN.md`](docs/M1-COMPILED-DESIGN.md).
Requirement-by-requirement evidence is in
[`docs/M1-COMPLETION.md`](docs/M1-COMPLETION.md), and signed-boundary provenance is defined in
[`docs/releases/blueprint-m1-v0.2.0.md`](docs/releases/blueprint-m1-v0.2.0.md).

## M2 Codex-native `/goal`

The repository-local `/goal` skill is at `.codex/skills/goal/SKILL.md`. Its MCP registration is
at `.codex/config.toml`; the server is the local `blueprint-mcp` binary and communicates over
newline-delimited JSON-RPC stdio.

The five lifecycle tools are:

```text
blueprint_create_goal
blueprint_compile_goal
blueprint_get_blocking_questions
blueprint_answer_question
blueprint_status
```

M2 writes only typed goal records and derived `.blueprint/compilations/` artifacts. It does not
expose arbitrary graph mutation, arbitrary file writes, model access, or code generation. The
compiled M2 contract is in [`docs/M2-COMPILED-DESIGN.md`](docs/M2-COMPILED-DESIGN.md).

Evidence is in [`docs/M2-COMPLETION.md`](docs/M2-COMPLETION.md), with signed provenance in
[`docs/releases/blueprint-m2-v0.3.0.md`](docs/releases/blueprint-m2-v0.3.0.md).

## Validation

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

M0 and M1 remain independent of model clients, network runtimes, databases, MCP servers, Codex
skills, hooks, UI, code generators, and Tattoo AI OS dependencies. M2 adds only its local
Codex-specific MCP and skill boundary.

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

SQLite is a future rebuildable projection. It is not implemented in M0 or M1. Git-backed
semantic and graph records remain authoritative.

## Important distinction

The compiler has two modes:

- **Expansion:** construct the maximum credible possibility space.
- **Commitment:** select the smallest defensible implementation path supported by evidence.

The blueprint defines possibilities. Evidence earns implementation.
