# Blueprint Compiler M9 v1.0.10

This signed M9 follow-up closes the per-category differential mutation proof.

## Proven

- source, goal, graph, decision, action-packet, and validator artifacts are
  each independently tested as frozen corpus entries;
- mutating one category reports exactly that artifact;
- every category mutation makes the differential report ineligible for review;
- trusted hashes remain unchanged by candidate output.

## Release evidence

- parent tag: `blueprint-m9-v1.0.9`;
- package version: `1.0.10`;
- Cargo.lock SHA-256:
  `0925906bbf056c176ab70ed9a5309674b8bf135b2d51f58c4685f44b5f335c56`;
- workspace test count: 65 passing;
- full workspace tests and clippy with `-D warnings`: passing.
