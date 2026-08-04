# Blueprint Compiler M6 v0.7.0

M6 seals the objective and action-packet compiler on top of signed
`blueprint-m5-v0.6.0`.

## Proven

- M6 semantic goal compiled with seven locked governing terms;
- typed build objectives with source outcome, proof obligations, decisions,
  architecture change, dependency closure, expected delta, evidence,
  reversibility, priority, risk, and status;
- immutable action packets with governing terms, requirements, decisions,
  affected architecture, path boundaries, interfaces, invariants, non-goals,
  commands, acceptance tests, known holes, budget, reversibility, and source
  artifact hash;
- deterministic canonical serialization and bounded-field validation;
- Git-backed objective and packet persistence with source round trips;
- no Codex execution, repository mutation, SQLite, networking, or model client.

## Release evidence

- parent tag: `blueprint-m5-v0.6.0`;
- package version: `0.7.0`;
- Cargo.lock SHA-256: `687a9692911e46b587e6eda9009a4118777e5b1957f3344ad86550b8e5297377`;
- workspace test count: 48 passing;
- full workspace tests and clippy with `-D warnings`: passing.
