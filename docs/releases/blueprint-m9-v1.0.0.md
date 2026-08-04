# Blueprint Compiler M9 v1.0.0

M9 establishes the first safe-self-hosting contract on top of signed
`blueprint-m8-v0.9.0`. This release seals the frozen-corpus and deterministic
differential-comparison boundary; promotion, protected-subsystem changes, and
rollback remain explicit human-approval gates.

## Proven

- five locked M9 semantic terms compiled with provisional closure preserved;
- typed frozen corpus entries and manifest state;
- deterministic canonical manifest serialization and Git-backed round-trip;
- manifest validation binds schema, unique artifacts, lowercase digests, and
  the canonical manifest hash;
- differential comparison that classifies missing and changed candidate
  artifacts, duplicate or unexpected candidate output, while accepting
  byte-identical output;
- deterministic Git-backed differential-report persistence;
- no self-promotion, protected-subsystem mutation, SQLite, or model authority.

## Release evidence

- parent tag: `blueprint-m8-v0.9.0`;
- package version: `1.0.0`;
- M9 goal compilation artifact SHA-256:
  `04389596a3d7dbdddd0eda8b22684b826bad74f1fd0639451127b469d9e77960`;
- Cargo.lock SHA-256:
  `92c09b4cbc10c44fcdd5414aefa8df8ddf6dcf4994a3b15ac00d3fe1e0bea8f1`;
- workspace test count: 58 passing;
- full workspace tests and clippy with `-D warnings`: passing.

This is not a claim that the complete M9 bootstrap exit proof is finished;
the sealed contract is the bounded first M9 objective and its evidence.
