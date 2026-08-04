# Blueprint Compiler M9 v1.0.3

This signed M9 follow-up adds the negative differential proof on top of
`blueprint-m9-v1.0.2`.

## Proven

- trusted M8 and current candidate remain byte-identical on the exercised
  historical and current corpus;
- a temporary candidate compiler behavior change produces a different
  artifact, which the differential gate detects;
- the changed candidate is not committed or promoted;
- proof hashes and limitations are preserved in
  `docs/M9-BOOTSTRAP-PROOF.md`.

## Release evidence

- parent tag: `blueprint-m9-v1.0.2`;
- package version: `1.0.3`;
- Cargo.lock SHA-256:
  `594070d540935af93d80b2b6675022441ab7345c69176fd531902a4a317081ce`;
- workspace test count: 60 passing;
- full workspace tests and clippy with `-D warnings`: passing.
