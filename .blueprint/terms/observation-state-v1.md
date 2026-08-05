+++
id = "blueprint.observation-state"
version = 1
status = "locked"
scope = ["blueprint-compiler-evidence-qualification"]
+++

# Observation state

The typed distinction between a claim state directly observed from evidence and one inferred from evidence, rules, or other claims.

## Exclusions

- Treating an inference as a direct observation.
- A claim with no evidence source.
- A reliability assessment.

## Implications

- Observed-only requirements reject inferred evidence.
- Inferred state retains the supporting evidence reference and remains distinguishable.
- Claim admission records the observation state it accepted or rejected.
