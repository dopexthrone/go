+++
id = "blueprint.execution-budget"
version = 1
status = "locked"
scope = ["blueprint-compiler-m6"]
+++

# Execution budget

A finite, explicit bound on the commands, time, paths, or implementation
surface permitted for one future action.

## Exclusions

- Autonomous continuation.
- Permission to exceed forbidden paths or milestone scope.

## Implications

- The budget is part of the immutable action packet.
