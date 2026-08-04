+++
id = "blueprint.architecture-compiler"
version = 1
status = "locked"
scope = ["blueprint-compiler-m5"]
+++

# Repository and architecture compiler

A deterministic compiler pass that connects compiled project meaning and
decisions to observed repository structure and typed architecture boundaries,
while preserving proposals separately from observed facts.

## Exclusions

- Arbitrary repository mutation.
- Model inference as authoritative architecture.
- SQLite or graph-database truth.

## Implications

- Changed decisions produce explainable affected cones.
- Unaffected components remain visible.
