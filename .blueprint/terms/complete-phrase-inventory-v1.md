+++
id = "blueprint.complete-phrase-inventory"
version = 1
status = "locked"
scope = ["blueprint-compiler-epistemic-gates", "controlled-goal-source"]
+++

# Complete phrase inventory

A canonical sequence of non-empty source segments that concatenates exactly to a controlled goal source and explicitly classifies every decision-bearing segment with its governing term reference or preserved unknown state.

## Exclusions

- A best-effort extraction from arbitrary prose.
- A list of phrases that leaves unclassified source text.
- A claim that zero known holes proves source coverage.

## Implications

- Gaps, overlaps, and empty segments reject inventory completeness.
- Every decision-bearing segment enters semantic resolution.
- A complete inventory can support a non-provisional closure claim only when its unknown gate passes.
