+++
id = "blueprint.workbench-loop-selection"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench loop selection

A deterministic read-only operation that evaluates authoritative persistent-loop
state and returns one ready objective or one explicit stop reason.

## Exclusions

- Mutating objective or execution records.
- Selecting an objective whose status is not ready.
- Ignoring a persisted stop reason.

## Implications

- Selection is reproducible for equal authoritative state.
- Priority ordering is explicit and stable.
- No-ready-objective is represented as a stop result.
