+++
id = "blueprint.multi-cycle-proof"
version = 1
status = "locked"
scope = ["blueprint-compiler-restart-continuation"]
+++
# Multi-cycle proof

Deterministic evidence over more than one interrupted and resumed compiler cycle
showing that each valid continuation is stable and no cycle is applied twice.

## Exclusions

- A single restart example.
- Unrecorded manual recovery.
- A claim based only on passing unit tests unrelated to restart state.

## Implications

- The proof retains canonical records for each cycle.
- Equivalent restart sequences produce equivalent decision evidence.
- A stale or consumed cycle is explicitly rejected.
