# M0 integration tests

Workspace-level acceptance scenarios live in `crates/blueprint-cli/tests/cli.rs` so Cargo runs
them against the actual `blueprint` executable. Crate-local invariant tests live beside the
domain, source, validation, and engine code they prove.
