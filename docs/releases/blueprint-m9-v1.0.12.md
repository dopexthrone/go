# Blueprint Compiler M9 v1.0.12

This signed M9 follow-up materializes fixed expected-artifact hashes for the
historical regression corpus.

## Proven

- source, semantic, graph, invalidation, decision, action-packet, and validator
  canonical bytes have fixed SHA-256 expectations;
- candidate regeneration cannot rewrite those expectations;
- any change to a historical artifact fails the corpus test deterministically.

## Release evidence

- parent tag: `blueprint-m9-v1.0.11`;
- package version: `1.0.12`;
- Cargo.lock SHA-256:
  `18de058c6dd9892cc0af9fd15b3e7ea77d433b187a748e79ed686e11de6c0915`;
- workspace test count: 66 passing;
- full workspace tests and clippy with `-D warnings`: passing.
