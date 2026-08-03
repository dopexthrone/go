+++
id = "blueprint.goal-interaction-loop"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "goal-lifecycle"]
+++

# Goal interaction loop

A bounded conversation that captures a desired outcome, returns deterministic blocking questions, accepts exact answers, and emits a revised versioned goal compilation without entering implementation.

## Exclusions

- An autonomous build loop.
- A conversation that silently discards unresolved meaning.
- A code-generation action.

## Implications

- The loop is reproducible from source and typed tool calls.
- Blocking questions remain until their holes are resolved or explicitly retained.
- The loop has a visible terminal compilation artifact.
