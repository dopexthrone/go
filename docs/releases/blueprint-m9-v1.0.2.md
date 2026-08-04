# Blueprint Compiler M9 v1.0.2

This signed M9 follow-up records the first trusted-version differential
bootstrap proof on top of `blueprint-m9-v1.0.1`.

## Proven

- a compiler built from signed M8 produces byte-identical M0 and M1 output to
  the current candidate on the historical M8 source corpus;
- the same trusted/candidate pair produces byte-identical output on current M9
  source;
- proof hashes and limitations are preserved in `docs/M9-BOOTSTRAP-PROOF.md`;
- no autonomous promotion or protected-subsystem authorization is implied.

## Release evidence

- parent tag: `blueprint-m9-v1.0.1`;
- package version: `1.0.2`;
- Cargo.lock SHA-256:
  `aa7dd33fc3ec25cd9c683de0932e3647cd5490b61750b6976a2c99c3dc9f7aee`;
- workspace test count: 60 passing;
- full workspace tests and clippy with `-D warnings`: passing.
