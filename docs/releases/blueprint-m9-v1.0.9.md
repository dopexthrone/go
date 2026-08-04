# Blueprint Compiler M9 v1.0.9

This signed M9 follow-up exposes persisted frozen-corpus verification through
the deterministic CLI boundary.

## Proven

- the CLI loads and validates a trusted Git-backed corpus manifest;
- candidate source paths are constrained to the candidate root;
- identical candidate bytes produce an eligible differential report;
- changed candidate bytes produce a review-required difference;
- reports can be persisted canonically under `.blueprint/differential/`;
- the CLI integration proof exercises both outcomes.

## Release evidence

- parent tag: `blueprint-m9-v1.0.8`;
- package version: `1.0.9`;
- Cargo.lock SHA-256:
  `1417de8b4f4dccad105437b814002f29b8674b424bec3883ffaf464155b726fb`;
- workspace test count: 64 passing;
- full workspace tests and clippy with `-D warnings`: passing;
