+++
id = "blueprint.bounded-experiment"
version = 1
status = "locked"
scope = ["blueprint-compiler-novel-claim-lifecycle"]
+++

# Bounded experiment

A predeclared test of one hypothesis with finite permitted actions, resources, observation rule, and stop condition.

## Exclusions

- Autonomous open-ended exploration.
- An experiment whose success criteria change after observation.
- An irreversible action without authority.

## Implications

- Its bounds are validated before execution.
- It produces an observation or explicit inconclusive result.
- Exceeding a bound rejects verification.
