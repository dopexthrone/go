# Typed graph model

Initial node kinds:

```text
SemanticTerm
Goal
Observation
Outcome
ProofObligation
Requirement
Decision
DecisionAlternative
ArchitectureComponent
Interface
Invariant
Evaluation
BuildObjective
ActionPacket
Execution
RuntimeEvidence
```

Initial relationships:

```text
GOVERNS
REQUIRES
ENABLES
CONSTRAINS
CONFLICTS_WITH
SUPPORTS
CONTRADICTS
TESTS
IMPLEMENTS
REALIZES
INVALIDATES
SUPERSEDES
PRODUCES
```

Every edge is explicit and addressable. Similarity may suggest candidate edges but cannot create authoritative relationships.

Upstream changes calculate an affected dependency cone and mark downstream decisions, objectives, and action packets stale.
