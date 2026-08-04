# M10 compiled design

Status: active milestone; first bounded objective implemented and verified.

Source goal: `.blueprint/goals/blueprint.goal.m10-operational-workbench-v1.md`

## Trusted outcome

The workbench is a projection of Git-backed compiler state, not an alternate
authority. It may propose mutations only through typed compiler operations.

## Governing terms

`operational workbench`, `typed compiler operation`, `authoritative workbench
state`, and `workbench stale state` are locked M10 terms at version 1.

## Architecture decisions

1. Keep M10 file-authoritative and rebuildable; do not introduce SQLite,
   networking, MCP, or Codex App Server integration.
2. Put projection and operation contracts in the existing domain/source/engine
   crates; do not create a sixth crate or a UI runtime.
3. Make stale, unresolved, provisional, and absent records explicit in the
   projection rather than filtering them out.
4. Treat every mutation as a typed proposal validated by the compiler; rejected
   proposals must not change authoritative bytes.

## First bounded objective

Implement the typed `WorkbenchProjection` domain contract and deterministic
canonical serialization from existing Git-backed records. It must support a
read-only snapshot first; mutation operations and any UI or App Server remain
later M10 objectives.

## Exit evidence for the first objective

- identical source state produces byte-identical projection bytes;
- stale and provisional records remain represented;
- missing optional records are explicit rather than silently fabricated;
- round-trip source tests preserve the contract;
- M0–M9 artifacts and tests remain reproducible.

The first objective is implemented as `WorkbenchProjection`, canonical source
read/write functions, and `blueprint workbench snapshot`. Mutation operations,
UI projections, SQLite, MCP, and Codex App Server remain inactive.
