+++
id = "blueprint.verified-execution"
version = 1
status = "locked"
scope = ["blueprint-compiler-m7"]
+++

# Verified execution

An isolated action-packet run whose candidate is accepted only after
independent deterministic validation passes.

## Exclusions

- Codex completion claims as acceptance evidence.
- Unbounded or autonomous continuation.

## Implications

- Execution state transitions are explicit.
- Rejected candidates remain recorded.
