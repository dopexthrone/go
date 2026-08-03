+++
id = "language.semantic-hole"
version = 1
status = "locked"
scope = ["blueprint-compiler"]
+++

# Semantic hole

An explicit unresolved meaning preserved in project state because selecting a plausible interpretation would alter a decision or implementation consequence.

## Exclusions

- A generic TODO with no semantic effect.
- An implementation defect.
- An unknown that cannot affect the active decision.

## Implications

- A blocking semantic hole stops compilation.
- A non-blocking hole remains visible in the compiled artifact.
- Resolution records the answer, source, affected nodes, and resulting graph changes.
