# Blueprint Compiler M10 v1.1.0

This signed release implements the first bounded M10 operational-workbench
objective.

## Proven

- M10 terms and goal compile implementation-ready with zero detected holes,
  while closure remains provisional because inventory coverage is incomplete;
- `WorkbenchProjection` is a typed, deterministic, read-only projection;
- source and graph ordering changes produce identical projection bytes and
  artifact hashes;
- provisional semantic closure and absent graph state remain representable;
- `blueprint workbench snapshot` persists `.blueprint/workbench/projection-v1.json`;
- the persisted projection round-trips from Git-backed source;
- workspace tests and warning-denying Clippy pass.

## Explicitly inactive

Mutation operations, UI/App Server integration, SQLite, networking, and
autonomous continuation remain outside this release.
