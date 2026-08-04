+++
id = "blueprint.operational-workbench"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Operational workbench

A human-readable projection of authoritative compiler state that lets a user
inspect and operate the current long-horizon goal, milestone, semantic holes,
decisions, architecture, objectives, executions, validation, stale state, and
evidence without reconstructing them from terminal output.

## Exclusions

- A second source of truth.
- Direct mutation of compiler records outside typed operations.
- Automatic continuation or Codex execution.

## Implications

- Every displayed item traces to a Git-backed record or explicit absence.
- The projection exposes stale and provisional state instead of hiding it.
- User mutations are proposals to compiler operations, not arbitrary file writes.
