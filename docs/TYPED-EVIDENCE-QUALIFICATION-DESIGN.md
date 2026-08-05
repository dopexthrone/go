# Typed evidence qualification design

## Bounded outcome

Claims are admitted only when one typed evidence record has reconstructable
provenance and meets the claim's authority, freshness, reliability, and
observation-state requirements.

## Ontology

```text
EvidenceRecord
├── id and source reference (provenance)
├── authority
├── freshness
├── reliability
└── observation state: observed | inferred

ClaimRequirement
└── minimum authority, freshness, reliability, observation requirement

qualify
→ accepted | rejected(reason[])
```

The ordering is explicit and finite. No numeric confidence is used. An inferred
record may support an inference-permitted claim but cannot satisfy an
observed-only requirement.

## Boundary

This objective qualifies a supplied evidence record; it does not fetch sources,
run experiments, evaluate policies, or make a world-facing truth claim.
Evidence lifecycle and experiment design are the following bounded objective.
