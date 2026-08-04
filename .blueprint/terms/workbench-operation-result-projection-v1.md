+++
id = "blueprint.workbench-operation-result-projection"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench operation-result projection

A deterministic projection of retained typed proposal evaluations, including
rejections, that informs review without authorizing a write or execution.

## Exclusions

- Treating an accepted evaluation as application authority.
- Hiding rejected or malformed proposals.
- Ordering by filesystem enumeration.

## Implications

- Every retained result remains traceable to its operation identity.
- Rejections remain visible as evidence.
- Equal source records produce equal projection bytes.
