# Blueprint Compiler M8 v0.9.0

M8 seals the bounded persistent build-loop contract on top of signed
`blueprint-m7-v0.8.0`.

## Proven

- M8 semantic goal compiled with five locked governing terms;
- authoritative loop state with horizon, active milestone, objectives,
  executions, and persisted stop reason;
- deterministic ready-objective selection with explicit no-ready stop;
- stop-state precedence for semantic, conflict, authorization, security,
  validation, budget, consistency, and scope boundaries;
- Git-backed loop-state serialization and round-trip evidence;
- no autonomous continuation, workbench, SQLite projection, or later-milestone
  capability.

## Release evidence

- parent tag: `blueprint-m7-v0.8.0`;
- package version: `0.9.0`;
- Cargo.lock SHA-256: `32184e0ca32da7b7439e8d892e08eb813222faf642f179e12d9461ff3d40e642`;
- workspace test count: 50 passing;
- full workspace tests and clippy with `-D warnings`: passing.
