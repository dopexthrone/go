+++
id = "blueprint.deterministic-compilation"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0"]
+++

# Deterministic compilation

Compilation for which equal typed source state and equal compiler version produce equal canonical artifact bytes and an equal artifact hash.

## Exclusions

- Equality that depends on timestamps, random values, or absolute paths.
- Model-generated output.
- Similar but byte-different artifacts.

## Implications

- Source records are sorted by typed identity.
- Compiler version participates in artifact identity.
- Repeated compilation can be tested byte for byte.
