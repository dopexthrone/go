+++
id = "blueprint.stable-typed-identifier"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0"]
+++

# Stable typed identifier

A validated lowercase dot-separated identifier stored behind a Rust newtype so invalid raw strings cannot enter M0 domain state.

## Exclusions

- A display title.
- A filesystem path.
- An unchecked string accepted at a domain boundary.
- A UUID or database-generated key.

## Implications

- Invalid lexical forms fail before compilation state is constructed.
- Term, goal, and pass identities use distinct Rust types.
- The canonical text survives serialization without reinterpretation.
