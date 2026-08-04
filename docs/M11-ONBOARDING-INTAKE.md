# M11 studio onboarding and workflow-evidence intake

Status: intake contract; no studio policy is accepted yet.

The compiler must validate the draft semantic pack against one observed,
bounded workflow before locking the terms. The studio may provide evidence from
any authorized connector set; the provider is not assumed in advance.

## Required intake order

| Order | Term | Evidence the studio must supply | Current state |
|---:|---|---|---|
| 1 | Real operational workflow | Initiating event, actors, handoffs, decisions, permitted actions, completion, failures, intended outcome | missing |
| 2 | Studio work state | Current facts, owners, blockers, provenance, tenant boundary, permitted next action | missing |
| 3 | Workflow state | Named states, entry/exit evidence, valid/invalid transitions, authority | missing |
| 4 | Normalized event | One source event, identifiers, timestamps, tenant, payload, provenance, deduplication key | missing |
| 5 | Identity resolution | Matching evidence, conflicts, provisional/confirmed rule, reversal procedure | missing |
| 6 | Permission boundary | Actor, tenant, resource, action, role, delegation, denial rule, expiry | missing |
| 7 | Human approval | Exact proposed action, approver, evidence shown, authority, expiry, approval record | missing |
| 8 | Bounded approved action | Immutable target, parameters, side effects, idempotency, expected and failure outcomes | missing |
| 9 | Typed work item | Obligation type, origin, owner, lifecycle, blocker, resolution evidence | missing |
| 10 | Neglected or unresolved work | Workflow expectation, feasibility, elapsed boundary, or exact blocker | missing |
| 11 | Audit history | Material change sequence, actor, authority, source, correction, correlation | missing |
| 12 | Failure recovery | Partial effects, safe state, retry/compensation/escalation, limits, evidence | missing |
| 13 | Business outcome verification | Baseline, intended change, measurement rule, authoritative evidence, observation window | missing |

## Compiler behavior

- The compiler may ask bounded questions for missing evidence.
- It may propose candidate interpretations and alternatives.
- It must preserve conflicts and unknowns.
- It must not lock a term from definitions alone.
- It must not select a connector, permission, workflow policy, or action on the
  studio's behalf.
- A term becomes eligible for locking only after its tests pass against observed
  studio evidence.

## First intake packet

Provide one workflow slice with:

1. studio identity;
2. workflow name and intended outcome;
3. initiating event;
4. systems or records actually used;
5. actors and handoffs;
6. current states and transitions;
7. one representative unresolved or neglected obligation;
8. one permitted next action;
9. required human approval;
10. completion and business-outcome evidence;
11. one known failure or recovery case.

The packet may be supplied as redacted notes or existing studio records. No
connector implementation is required for intake.
