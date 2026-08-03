+++
id = "blueprint.deterministic-graph-serialization"
version = 1
status = "locked"
scope = ["blueprint-compiler-m1", "graph-artifacts"]
+++

# Deterministic graph serialization

Canonical graph artifact formation in which semantically identical typed graph state, compiler version, and schema version produce byte-identical JSON and the same artifact hash regardless of source enumeration order.

## Exclusions

- Stability across a declared compiler-version or schema-version change.
- Serialization whose order depends on filesystem enumeration.
- Equality that ignores emitted bytes.

## Implications

- Nodes and edges are canonically ordered before hashing.
- Artifact identity includes compiler and schema versions.
- The artifact hash excludes only its own field.
