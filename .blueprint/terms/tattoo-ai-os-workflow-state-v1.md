+++
id = "tattoo-ai-os.workflow-state"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Workflow state

A named, typed position within an operational lifecycle that defines what is
currently true, what evidence is required for that state, and which transitions
are permitted next.

## Exclusions

- An arbitrary free-text status.
- A user-interface label with no transition rules.
- A task priority.
- A general description of progress.
- A state inferred solely from elapsed time.

## Implications

- State transitions are explicit and auditable.
- Invalid transitions are rejected.
- Conflicted and unresolved states remain possible.
- Agents may not invent a new state during execution.
- State names retain stable meaning across workflow versions.
