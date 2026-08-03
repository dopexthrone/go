+++
id = "blueprint.semantic-inventory-status"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "goal-compilation"]
+++

# Semantic inventory status

The evidence state describing whether the compiler has proven that its inspected phrase inventory covers every decision-bearing phrase in a goal; `incomplete` means that exhaustive coverage has not been proven.

## Exclusions

- The number of detected semantic holes.
- A measure of implementation readiness.
- A model confidence score.

## Implications

- M0 emits `incomplete` because phrase detection depends on explicit source declarations.
- Zero detected holes cannot upgrade an incomplete inventory.
- A future complete status requires a separate deterministic proof obligation.
