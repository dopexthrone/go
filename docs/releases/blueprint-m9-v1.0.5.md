# Blueprint Compiler M9 v1.0.5

This signed M9 follow-up adds executable coverage for the complete frozen
artifact category set on top of `blueprint-m9-v1.0.4`.

## Proven

- one deterministic frozen corpus can carry semantic, graph, decision,
  action-packet, and validator artifacts;
- all five categories survive canonical ordering and compare byte-identically;
- the corpus remains subject to the existing manifest, differential, rollback,
  and protected-subsystem gates.

## Release evidence

- parent tag: `blueprint-m9-v1.0.4`;
- package version: `1.0.5`;
- Cargo.lock SHA-256:
  `e9454d3bca3d67d60a58e2ab8e3e29fd5da1d19f7d9300eece7b426233e8b8ae`;
- workspace test count: 61 passing;
- full workspace tests and clippy with `-D warnings`: passing.
