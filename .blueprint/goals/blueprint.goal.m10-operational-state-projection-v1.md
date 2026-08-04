+++
id = "blueprint.goal.m10-operational-state-projection"
version = 1
status = "draft"
governing_terms = [
  { id = "blueprint.authoritative-workbench-state", version = 1 },
  { id = "blueprint.workbench-application-evidence", version = 1 },
  { id = "blueprint.operational-workbench", version = 1 },
]
decision_phrases = [
  { phrase = "authoritative loop state in the projection", blocking = true, term_id = "blueprint.authoritative-workbench-state", term_version = 1 },
  { phrase = "application evidence remains visible", blocking = true, term_id = "blueprint.workbench-application-evidence", term_version = 1 },
  { phrase = "absent loop state is explicit", blocking = true, term_id = "blueprint.authoritative-workbench-state", term_version = 1 },
  { phrase = "deterministic operational workbench projection", blocking = true, term_id = "blueprint.operational-workbench", term_version = 1 },
]
+++

# M10 operational state projection

The workbench projection exposes the current authoritative persistent-loop
state when initialized and all compiler-recorded application evidence, while
preserving absent loop state explicitly and remaining deterministic.
