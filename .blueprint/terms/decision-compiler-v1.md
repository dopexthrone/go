+++
id = "blueprint.decision-compiler"
version = 1
status = "locked"
scope = ["blueprint-compiler-m4"]
+++

# Decision compiler

A deterministic compiler pass that frames a decision, eliminates alternatives
that violate hard constraints, compares remaining alternatives using explicit
criteria and evidence, and compiles a selected alternative only when its proof
obligations and validation tests are defined.

## Exclusions

- Arbitrary numeric confidence scores.
- First-feasible or first-listed selection.
- Tests written only to support a preferred alternative.

## Implications

- Decision-bearing meanings resolve before evaluation.
- Invalid alternatives are rejected before valid alternatives are ranked.
- Unresolved blocking unknowns prevent compilation.
