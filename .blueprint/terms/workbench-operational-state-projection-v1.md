+++
id = "blueprint.workbench-operational-state-projection"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench operational state projection

A deterministic projection of Git-backed loop state and workbench application
evidence that preserves absent state explicitly and never becomes a second
authority.

## Exclusions

- Runtime session memory as state.
- Fabricated loop state when the authoritative file is absent.
- Replacing compiler validation with a presentation projection.

## Implications

- Initialized loop state is visible in the projection.
- Application evidence is canonically ordered by operation identity.
- Missing loop state is represented as `None`.
