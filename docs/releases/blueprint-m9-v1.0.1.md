# Blueprint Compiler M9 v1.0.1

This signed M9 follow-up adds the explicit self-hosting review gate on top of
`blueprint-m9-v1.0.0`.

## Proven

- typed promotion disposition remains human-controlled;
- self-hosting review requires trusted/candidate identity alignment;
- differential output must be eligible before review can proceed;
- corpus manifest hash and rollback reference are mandatory;
- protected subsystem changes require explicit approval evidence;
- review state is canonically serialized and persisted in Git-backed evidence.

## Release evidence

- parent tag: `blueprint-m9-v1.0.0`;
- package version: `1.0.1`;
- Cargo.lock SHA-256:
  `ec3d3370a594ee0b34378933414796293e17badf8ed031b73a58755177d9134e`;
- workspace test count: 60 passing;
- full workspace tests and clippy with `-D warnings`: passing.

Promotion remains a later human-authorized operation; this release adds the
gate and evidence contract without autonomous self-promotion.
