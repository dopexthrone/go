+++
id = "blueprint.differential-compilation"
version = 1
status = "locked"
scope = ["blueprint-compiler-m9"]
+++

# Differential compilation

A deterministic comparison of trusted and candidate compiler outputs over the
same frozen source corpus, including semantic, graph, invalidation, and
validator differences.

## Exclusions

- Comparing only final exit status.
- Treating expected differences as unreviewed regressions.

## Implications

- Every difference is classified and reviewable.
