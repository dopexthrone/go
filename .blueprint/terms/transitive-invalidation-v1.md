+++
id = "blueprint.transitive-invalidation"
version = 1
status = "locked"
scope = ["blueprint-compiler-m1", "dependency-invalidation"]
+++

# Transitive invalidation

A deterministic state transition that computes a dependency cone from an explicit changed node and marks every and only node in that cone stale.

## Exclusions

- Changing the lifecycle status of the changed root.
- Invalidating all graph nodes as a conservative fallback.
- Inferring an invalidation arc not authored in graph source.

## Implications

- Unaffected nodes remain byte-for-byte unchanged.
- Repeated invalidation from the same root is idempotent.
- The returned stale set equals the dependency cone.
