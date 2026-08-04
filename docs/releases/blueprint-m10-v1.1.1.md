# Blueprint Compiler M10 v1.1.1

This signed release implements the second bounded M10 objective: the typed
mutation proposal and rejection contract.

## Proven

- M10 mutation goal compiles implementation-ready with zero detected holes and
  provisional semantic closure;
- proposals bind schema, operation identity, target, typed transition,
  source-artifact hash, and rationale;
- pure evaluation returns deterministic accepted or rejected dispositions;
- invalid lowercase/hash, schema, rationale, and milestone inputs reject with
  stable reasons;
- evaluation performs no authoritative write;
- operation results round-trip through Git-backed canonical JSON;
- workspace tests and warning-denying Clippy pass.

## Explicitly inactive

Applying accepted operations, UI/App Server integration, SQLite, networking,
and autonomous continuation remain outside this release.
