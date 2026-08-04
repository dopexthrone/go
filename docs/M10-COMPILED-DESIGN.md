# M10 compiled design

Status: active milestone; five bounded objectives implemented and verified.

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

## Next bounded objective: mutation contract

Source goal: `.blueprint/goals/blueprint.goal.m10-mutation-contract-v1.md`

Implement only the typed proposal/result contract and pure validation. Every
proposal must bind an operation identity, target, requested transition, and
source artifact hash. Rejection must be deterministic and side-effect free.
No command in this objective may write an authoritative record or select a
later milestone.

The contract is implemented as `WorkbenchMutationProposal`, typed mutation
variants, `WorkbenchOperationResult`, pure engine evaluation, and Git-backed
operation-result persistence. Accepted results are not execution authority;
rejected results are retained as explicit evidence.

## Next bounded objective: authority-gated application

Source goal: `.blueprint/goals/blueprint.goal.m10-operation-application-v1.md`

Use `BuildLoopState` as the existing authoritative record for one bounded
transition. Validate the proposal against its canonical pre-state hash, apply
only a typed lifecycle transition to an existing target, and persist operation
evidence plus the loop state through fixed compiler-selected paths. No arbitrary
path writes, later-milestone activation, UI, SQLite, or network integration.

The operation is implemented by the pure `apply_workbench_mutation` engine
transition and `blueprint workbench apply`, which writes only the fixed loop
state and application-evidence paths after the gate passes.

## Next bounded objective: authoritative loop selection

The read-only `blueprint workbench select` operation evaluates the canonical
`BuildLoopState` through the existing `select_ready_objective` engine function.
It returns the highest-priority current ready objective or an explicit stop
reason, and never writes authoritative state. Selection remains distinct from
packetization, execution, and autonomous continuation.

## Next bounded objective: operational state projection

The projection now includes optional authoritative `BuildLoopState` and the
canonically ordered application-evidence records. Missing loop state remains
explicit; the projection never fabricates or becomes an alternate authority.

## Next bounded objective: operation-result projection

The projection also includes canonically ordered retained operation results,
including rejected proposals. These records are evidence only; they do not
authorize application or execution.

The M10 exit gate is compiled in `docs/M10-EXIT-AUDIT.md`; M10 remains active
until that signed audit is accepted and M11 is separately compiled and
activated.
