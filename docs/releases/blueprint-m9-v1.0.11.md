# Blueprint Compiler M9 v1.0.11

This signed M9 follow-up adds an isolated operational rollback rehearsal.

## Proven

- a candidate commit can be promoted in an isolated Git repository;
- the recorded trusted commit is an exact rollback reference;
- rollback restores the trusted tree and removes candidate-only files;
- rollback leaves the restored worktree clean;
- the rehearsal does not mutate the project repository or bypass signing.

## Release evidence

- parent tag: `blueprint-m9-v1.0.10`;
- package version: `1.0.11`;
- Cargo.lock SHA-256:
  `d8298f1f6e6be24f279c73d34f7ad7edc8eeb8fd653017eae9b56505c8a19834`;
- workspace test count: 65 passing;
- full workspace tests and clippy with `-D warnings`: passing.
