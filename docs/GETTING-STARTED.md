# Getting started

## Requirements

- Rust stable toolchain with Cargo
- Git

## Verify the checkout

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p blueprint-cli -- term validate
```

## Inspect compiler state

```sh
cargo run -p blueprint-cli -- compile
cargo run -p blueprint-cli -- goal compile
cargo run -p blueprint-cli -- graph compile
```

The commands only read and compile the Git-backed state unless a command is
explicitly documented as writing a compiler-owned artifact.

## Create a goal

Start with a concrete desired outcome. The lifecycle records decision-bearing
phrases, resolves them to registered terms, preserves unresolved meanings, and
emits a typed compilation artifact. The goal is ready for implementation only
when its blocking meanings are resolved.

See [Outcome-centric rails](OUTCOME-CENTRIC-RAILS.md) for the operating rules
and [Long-horizon goal](LONG-HORIZON-GOAL.md) for the broader architecture.
