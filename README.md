# Go

Go is a Rust toolchain for turning a stated outcome into a bounded, reviewable
delivery path. It keeps definitions, evidence, decisions, validation results,
and release history in version control.

The project is useful where a change must remain understandable after handoff:
requirements are explicit, dependencies are traceable, incomplete information
is retained rather than guessed, and a release is accepted only after the
declared checks pass.

## What it does

- records versioned terms and governed goals;
- identifies unresolved or unsupported claims before they guide a change;
- tracks evidence qualification, dependency cones, and invalidation;
- creates bounded action packets and validation records;
- preserves restart-safe continuation records;
- verifies candidate releases against a frozen corpus before human-approved
  promotion.

## Quick start

```sh
cargo run -p blueprint-cli -- term validate
cargo test --workspace
cargo run -p blueprint-cli -- goal compile
```

The source of record lives in [`.blueprint/`](.blueprint/). The compiler code
lives in [`crates/`](crates/), and the signed design and release record lives in
[`docs/`](docs/).

## Documentation

- [Overview](docs/OVERVIEW.md)
- [Getting started](docs/GETTING-STARTED.md)
- [Architecture checkpoint](docs/ARCHITECTURE-CHECKPOINT.md)
- [Outcome rails](docs/OUTCOME-CENTRIC-RAILS.md)
- [Long-horizon goal](docs/LONG-HORIZON-GOAL.md)

## Validation

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p blueprint-cli -- term validate
```

## Status

The current signed checkpoint proves the compiler gates for intent lineage,
term inventory, qualified evidence, novel-claim verification, bounded
resolution, restart continuity, bounded execution repair, and frozen-corpus
self-hosting. Live integrations and real-world outcomes remain separate
evidence objectives.
