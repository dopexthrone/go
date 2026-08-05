# Outcome-centric compilation rails

Status: compiler-core design contract; bounded IntentFrame slice implemented,
full recursive runtime not yet proven.

## Primary invariant

The compiler optimizes toward a verified outcome. The solution path is
replaceable. A runtime node may not act merely because a plausible path exists;
it must remain inside the outcome's compiled rails.

```text
authoritative outcome and current state
→ bounded objective
→ candidate action or experiment
→ independent validation
→ persisted state delta
→ next compiled objective
```

## Rails

Every bounded objective carries:

- outcome and governing semantic versions;
- current verified state and provenance;
- hard constraints and safety boundaries;
- proof obligations and evidence requirements;
- allowed capability, tool, and path surface;
- compute, time, and external-cost budget;
- expected state delta;
- deterministic acceptance and stop conditions.

The rail is a contract, not a prompt. Candidate model reasoning, generated code,
and proposed explanations never become authoritative without validation.

## Context continuity

The transcript is incidental. Durable continuity lives in Git-backed compiler
state: semantic source, graph state, dependency cones, proof records, candidate
artifacts, validation results, and explicit residue. A restarted process must
reconstruct its next action from that state rather than from conversational
memory.

## Novelty

When existing evidence cannot establish a claim, the compiler must compile an
evidence or experiment objective:

```text
hypothesis
→ predicted observation
→ falsification condition
→ bounded experiment
→ observation
→ outcome verification
→ accept, reject, or escalate
```

Training data may provide priors and analogies; it is not evidence of a novel
world-facing result.

## Current proof boundary

The current IntentFrame slice proves typed discourse metadata, proof-required
validation, and deterministic frame serialization. It does not yet prove:

- cross-turn lineage and correction invalidation;
- complete decision-bearing phrase inventory;
- typed evidence provenance and freshness;
- hypothesis/experiment/observation lifecycle;
- restart and interruption stability across multiple compiler cycles.

Those remain explicit compiler holes and must become bounded objectives before
any claim of structural low-entropy runtime stability.
