# M4 compiled design

Status: active milestone; semantic gate closed, implementation not yet sealed.

Source goal: `.blueprint/goals/blueprint.goal.m4-decision-compiler-v1.md`

Compilation artifact:

```text
35966ed6880d6b085f1b1722279d7ae3614ca2c8370c8f31223a47ef154b525d
```

## Governing terms

| phrase | registered meaning |
| --- | --- |
| `decision compiler` | `blueprint.decision-compiler@1` |
| `complete typed decision kernel` | `blueprint.decision-kernel@1` |
| `decision preference` | `blueprint.decision-preference@1` |
| `decision validity` | `blueprint.decision-validity@1` |

The artifact reports zero holes within the inspected phrase inventory, while
retaining `inventory_status: incomplete` and `closure_claim: provisional`.

## Bounded architecture

```text
blueprint-domain
    typed decision identity, lifecycle, kernel, alternatives, evidence,
    constraints, criteria, consequences, and validation tests

blueprint-engine
    pure kernel validation, hard-constraint elimination, deterministic
    comparison, and canonical decision serialization

blueprint-source
    Git-backed decision records and deterministic round-trip loading
```

M4 does not add repository indexing, architecture extraction, action packets,
Codex execution, SQLite, networking, or model clients.

## Decision procedure

```text
resolve governing terms
→ frame the question and scope
→ define hard constraints
→ reject invalid alternatives
→ define criteria, measurements, and thresholds
→ collect evidence and consequences
→ run kernel tests against every valid alternative
→ compare valid alternatives
→ preserve blocking unknowns
→ compile only a valid, reviewable selection
```

Validity precedes preference. First-feasible selection, arbitrary confidence
scores, and tests biased toward a preferred alternative are forbidden.

## First bounded implementation objective

Add the typed decision kernel and deterministic validation contract. It must
represent the full M4 kernel, preserve the lifecycle and side states, distinguish
candidate evidence from accepted evidence, reject hard-constraint violations,
and serialize in canonical order. No repository mutation or action execution is
authorized.

## M4 exit target

Compile the question:

```text
What evidence confirms that a chair rental actually occurred?
```

Compare credible alternatives and compile the rule:

```text
payment received
AND
(check-in recorded OR manager confirmation recorded)
```

Derive consequences for occupancy, payment reconciliation, remote management
visibility, dispute state, cancellation handling, data sources, and tests.
