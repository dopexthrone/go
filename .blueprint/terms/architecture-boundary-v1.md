+++
id = "blueprint.architecture-boundary"
version = 1
status = "locked"
scope = ["blueprint-compiler-m5"]
+++

# Architecture boundary

A typed ownership, trust, persistence, interface, or test boundary that limits
which components may depend on, call, own, persist, expose, or validate another
component.

## Exclusions

- An unrecorded convention.
- A model-proposed edge treated as accepted fact.
- A boundary introduced by a later milestone.

## Implications

- Boundary changes participate in invalidation.
- Forbidden paths and parallel conflicts can be derived later.
