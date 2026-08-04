# Blueprint Compiler M9 v1.0.7

This signed M9 follow-up records an approved candidate promotion without
performing Git or release mutation inside the compiler engine.

## Proven

- an approved self-hosting review can be recorded as immutable promotion evidence;
- promotion records retain the governing review, candidate commit, and release tag;
- newly recorded promotions begin in `Prepared` state;
- unapproved reviews and blank release identity fields are rejected deterministically;
- no implicit promotion or rollback mutation is performed by the record operation.

## Release evidence

- parent tag: `blueprint-m9-v1.0.6`;
- package version: `1.0.7`;
- Cargo.lock SHA-256: `b073bc83b32747ed808f9f9c5da2961cf5f2da079ef273ff70f8231d6e34808b`;
- workspace test count: 62 passing;
- full workspace tests and clippy with `-D warnings`: passing.
