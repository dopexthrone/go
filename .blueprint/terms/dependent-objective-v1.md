+++
id = "blueprint.dependent-objective"
version = 1
status = "locked"
scope = ["blueprint-compiler-lineage", "objective-compilation"]
+++

# Dependent objective

A compiled objective reachable from an explicit corrected-frame dependency by following declared invalidation arcs, excluding the corrected root itself.

## Exclusions

- An objective selected by semantic similarity or name matching.
- An unrelated objective invalidated as a conservative fallback.
- A root frame or root objective that caused the dependency traversal.

## Implications

- The set of dependent objectives equals the relevant deterministic dependency cone.
- A dependent objective becomes stale when its corrected upstream dependency is invalidated.
- A stale dependent objective cannot drive a new compilation until revalidated.
