+++
id = "blueprint.compiled-decision"
version = 1
status = "locked"
scope = ["blueprint-compiler"]
+++

# Compiled decision

A versioned decision state whose governing terms are resolved, valid alternatives have been compared, hard constraints are satisfied, material consequences are traced, dependencies are sufficiently closed, and deterministic acceptance obligations can be derived.

## Exclusions

- A preference.
- A model recommendation without traceable evidence.
- A validated real-world outcome.
- An architecture choice selected before alternatives and tests are defined.

## Implications

- A compiled decision may still be invalidated by runtime evidence.
- Implementation actions may be derived from it.
- It records alternatives, rationale, assumptions, risks, consequences, and tests.
