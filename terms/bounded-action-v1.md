+++
id = "blueprint.bounded-action"
version = 1
status = "locked"
scope = ["blueprint-compiler", "codex-execution"]
+++

# Bounded action

A single implementation objective whose meaning, dependencies, editable surface, invariants, acceptance conditions, and failure boundaries are sufficiently closed for one Codex execution.

## Exclusions

- An open-ended request to improve the project.
- A multi-system goal with unresolved architecture.
- A prompt that permits arbitrary repository changes.

## Implications

- Allowed and forbidden paths are explicit.
- Required tests are explicit.
- The action cannot be accepted solely because Codex claims completion.
