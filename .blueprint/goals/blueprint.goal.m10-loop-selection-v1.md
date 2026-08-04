+++
id = "blueprint.goal.m10-loop-selection"
version = 1
status = "draft"
governing_terms = [
  { id = "blueprint.persistent-build-loop", version = 1 },
  { id = "blueprint.ready-objective", version = 1 },
  { id = "blueprint.stop-condition", version = 1 },
  { id = "blueprint.authoritative-workbench-state", version = 1 },
]
decision_phrases = [
  { phrase = "highest-priority current objective", blocking = true, term_id = "blueprint.ready-objective", term_version = 1 },
  { phrase = "persisted stop reason forbids selection", blocking = true, term_id = "blueprint.stop-condition", term_version = 1 },
  { phrase = "read-only loop selection", blocking = true, term_id = "blueprint.persistent-build-loop", term_version = 1 },
  { phrase = "authoritative loop state", blocking = true, term_id = "blueprint.authoritative-workbench-state", term_version = 1 },
]
+++

# M10 authoritative loop selection

The workbench can deterministically inspect the authoritative persistent-loop
state and return either the highest-priority current ready objective or an
explicit stop reason, without mutating compiler state.
