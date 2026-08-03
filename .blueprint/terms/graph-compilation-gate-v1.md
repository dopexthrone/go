+++
id = "blueprint.graph-compilation-gate"
version = 1
status = "locked"
scope = ["blueprint-compiler-m1", "graph-compilation"]
+++

# Graph compilation gate

A deterministic precondition that refuses to compile any explicitly selected graph target whose lifecycle status is stale.

## Exclusions

- Automatic repair or revalidation of a stale target.
- A warning that still emits a target compilation.
- A gate based on model confidence.

## Implications

- Every rejected target is reported by exact node identity and version.
- Current targets remain eligible when graph validation passes.
- Invalidation has an observable enforcement consequence.
