+++
id = "blueprint.typed-compiler-operation"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Typed compiler operation

A named, schema-validated compiler command that accepts typed input, checks
authority and invariants, and produces deterministic authoritative state or a
typed rejection without exposing arbitrary repository mutation.

## Exclusions

- A UI-only action.
- A model suggestion treated as an accepted mutation.
- A caller-selected path write.

## Implications

- Inputs and outputs are inspectable and versioned.
- Rejected operations leave authoritative bytes unchanged.
- Successful operations emit evidence sufficient to rebuild the projection.
