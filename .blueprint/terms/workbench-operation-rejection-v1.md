+++
id = "blueprint.workbench-operation-rejection"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench operation rejection

A deterministic typed result explaining why a workbench mutation proposal
cannot be accepted under current authority, source-hash, schema, or invariant
checks.

## Exclusions

- A silent no-op.
- A confidence score.
- A rejected proposal partially written to authoritative state.

## Implications

- Rejection names the failed contract field or invariant.
- Rejected proposals preserve the pre-operation source bytes.
- The result is evidence that can be rendered by a workbench projection.
