+++
id = "blueprint.dependency-cone-validation"
version = 1
status = "locked"
scope = ["blueprint-compiler-resolution-packet"]
+++

# Dependency-cone validation

A deterministic check that a ResolutionPacket names exactly the canonical
dependency cone derived from its declared graph root and authoritative graph.

## Exclusions

- A caller-supplied cone accepted without graph traversal.
- A stale, partial, or guessed dependency set.
- A graph traversal that changes the authoritative graph.

## Implications

- The root and graph state are explicit validation inputs.
- Any exact-set mismatch rejects packet persistence.
- Equivalent graph inputs produce the same validated cone.
