+++
id = "blueprint.workbench-application-evidence"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench application evidence

A canonical record containing the evaluated proposal, disposition, pre-state
hash, post-state hash when applied, and the exact authoritative path changed.

## Exclusions

- A success message without hashes.
- A candidate result presented as applied state.
- Evidence that omits a rejection reason.

## Implications

- Accepted and rejected operations are independently auditable.
- A post-state can be reproduced from the pre-state and typed transition.
- The operation result remains rebuildable from Git-backed source.
