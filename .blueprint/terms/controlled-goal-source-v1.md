+++
id = "blueprint.controlled-goal-source"
version = 1
status = "locked"
scope = ["blueprint-compiler-epistemic-gates", "goal-compilation"]
+++

# Controlled goal source

A goal-source representation whose complete ordered text is supplied as canonical segments, each explicitly classified as contextual or decision-bearing before semantic compilation.

## Exclusions

- An unsegmented natural-language prompt.
- Implicit transcript boundaries.
- A model-selected segmentation without retained source text.

## Implications

- Segment concatenation reconstructs the exact controlled source text.
- The compiler can mechanically verify coverage without interpreting omitted text.
- Legacy goal source remains explicitly outside complete-inventory claims.
