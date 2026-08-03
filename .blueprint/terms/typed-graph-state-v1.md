+++
id = "blueprint.typed-graph-state"
version = 1
status = "locked"
scope = ["blueprint-compiler-m1", "graph-compilation"]
+++

# Typed graph state

A finite compiler state containing uniquely identified, positively versioned nodes and uniquely identified explicit edges whose node kinds, relationships, lifecycle statuses, source references, and invalidation directions are closed typed values.

## Exclusions

- A set of untyped JSON objects linked by naming convention.
- Relationships inferred from text similarity or model judgment.
- An external database or network service.

## Implications

- Every edge endpoint names an exact node identity and version.
- Unsupported node kinds, relationships, statuses, and directions fail parsing.
- Graph state can be validated without model involvement.
