# M3 compiled design

Status: active milestone; semantic gate closed for the compiled M3 goal. M3
exit proof remains incomplete.

Source goal: `.blueprint/goals/blueprint.goal.m3-outcome-proof-v1.md`

Compilation artifact:

```text
e053ad6b810665585e1d25f5d62d34b85f432e86b70bdc81063cd9001dd74668
```

## Semantic state

The M3 goal was compiled through the M2 MCP lifecycle. Three exact locked terms
were added and applied:

| phrase | state |
| --- | --- |
| `goal outcome can be trusted` | `blueprint.goal-outcome-trust@1` |
| `outcome and proof-obligation compiler` | `blueprint.outcome-proof-compiler@1` |
| `typed, reviewable evidence account` | `blueprint.typed-evidence-account@1` |

The artifact therefore reports:

```text
detected_holes: 0
inventory_status: incomplete
closure_claim: provisional
readiness: implementation_ready
```

The candidate proof obligations, evidence requirements, failure states, and
counterexamples remain candidate records. Accepted phrase-to-term derivations
are recorded separately with `accepted` provenance and human-attested
confidence; unresolved non-blocking holes remain explicit residue.
Claims whose meaningful terms are unsupported by the source outcome, or whose
outcome lacks an observable/testable signal, are also recorded as unresolved
residue rather than promoted.

## Architecture decisions genuinely required by M3

No repository, persistence, networking, model, action-packet, or execution
architecture decision is required for the first M3 contract. The bounded
architecture is:

```text
blueprint-domain
    typed outcome/proof records and provenance states

blueprint-engine
    pure derivation and deterministic canonical serialization

blueprint-mcp
    unchanged Codex-specific transport boundary
```

The following are explicitly deferred to later milestones:

* decision ranking and alternative selection (M4);
* repository and architecture extraction (M5);
* action packets (M6);
* Codex execution and worktrees (M7);
* SQLite or any graph database;
* autonomous continuation;
* Tattoo AI OS implementation.

## First bounded implementation objective

Add the smallest typed proof-obligation domain contract that can represent:

* outcome;
* evidence requirement;
* proof obligation;
* invariant;
* failure state;
* counterexample;
* required behaviour;
* derivation record and provenance/disposition;
* governing term references.

Implemented in `blueprint-domain` and `blueprint-engine`. The contract preserves
candidate records separately from accepted records, serializes deterministically,
and rejects unresolved goals before derivation. The engine also exposes an exact
dependent-goal query over the typed graph, filtering the transitive cone to
affected goal nodes only. It does not alter the M2 artifact schema or introduce
any deferred capability.

The source layer now persists and reloads the typed contract at a goal-scoped
`*-outcome-proof.json` path. A round-trip test proves the Git-backed record
preserves candidate provenance, accepted derivations, and unresolved residue.

## M3 gate

The semantic gate is satisfied for this compiled goal, the dependent-goal query
is proven against the graph cone, and the typed contract round-trips through the
source lifecycle. M3 remains active because the full exit proof still requires
an end-to-end persisted chair-occupancy artifact containing the complete
accepted-vs-candidate corpus and its graph-backed dependent-goal invalidation.
