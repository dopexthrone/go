+++
id = "blueprint.blocking-question"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "goal-resolution"]
+++

# Blocking question

A deterministic question derived from one blocking semantic hole whose answer can change the compiled goal state.

## Exclusions

- A general request for more context.
- A question about implementation details before goal meaning is resolved.
- A question that cannot alter any compiled record.

## Implications

- Every returned question names its goal and phrase.
- Questions are stable for identical source state.
- The compiler stops the interactive loop while blocking questions remain.
