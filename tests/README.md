# M0 and M1 integration tests

Workspace-level acceptance scenarios live in `crates/blueprint-cli/tests/cli.rs` so Cargo runs
them against the actual `blueprint` executable. Crate-local invariant tests live beside the
domain, source, validation, and engine code they prove.

`crates/blueprint-cli/tests/m1_proof.rs` runs the milestone proof in an isolated temporary tree:
it mutates one locked upstream term, observes M0 lock rejection and a changed graph artifact,
checks the exact cone and stale gate, restores the source, reproduces the original graph bytes,
and compiles source materialized from signed tag `blueprint-m0-v0.1.0` back to the M0 artifact
hash.

`crates/blueprint-mcp/tests/protocol.rs` drives the real local MCP executable through
`initialize`, `notifications/initialized`, `tools/list`, `tools/call`, blocking-question
retrieval, typed answer submission, and final compilation. It verifies that the loop stops before
code generation and writes only the typed goal and derived compilation artifact.
