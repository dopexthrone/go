+++
id = "blueprint.persistent-build-loop"
version = 1
status = "locked"
scope = ["blueprint-compiler-m8"]
+++

# Persistent build loop

A bounded state transition that loads authoritative compiler state, selects one
ready objective, executes and validates it, records evidence, and either stops
or returns to selection.

## Exclusions

- Autonomous continuation beyond a stop condition.
- Replacing Git-backed authority with a runtime projection.

## Implications

- Every iteration has an explicit input state and output evidence.
