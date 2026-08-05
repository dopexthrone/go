+++
id = "blueprint.outcome-verification"
version = 1
status = "locked"
scope = ["blueprint-compiler-novel-claim-lifecycle"]
+++

# Outcome verification

A deterministic decision that accepts, rejects, or escalates a hypothesis from its bounded experiment and retained observation.

## Exclusions

- Treating inconclusive evidence as success.
- Accepting a hypothesis before observation.
- Replacing a failed falsification check with confidence.

## Implications

- Accepted and rejected outcomes record their evidence path.
- Inconclusive results escalate rather than silently conclude.
- The outcome remains distinct from the hypothesis.
