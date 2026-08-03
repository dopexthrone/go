+++
id = "blueprint.implementation-ready-goal"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "goal-compilation"]
+++

# Implementation-ready goal

A compiled M0 goal whose governing term references resolve and whose explicitly declared phrase inventory contains no blocking semantic hole.

## Exclusions

- A claim that undeclared phrases were detected automatically.
- A goal with a blocking semantic hole.
- Authorization to generate or accept code.

## Implications

- Non-blocking holes remain visible.
- Readiness is derived rather than asserted by the source author.
- M0 readiness does not prove a runtime outcome.
