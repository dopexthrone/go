+++
id = "blueprint.goal.m10-operational-workbench"
version = 1
status = "draft"
governing_terms = [
  { id = "blueprint.operational-workbench", version = 1 },
  { id = "blueprint.typed-compiler-operation", version = 1 },
  { id = "blueprint.authoritative-workbench-state", version = 1 },
  { id = "blueprint.workbench-stale-state", version = 1 },
]
decision_phrases = [
  { phrase = "operational workbench", blocking = true, term_id = "blueprint.operational-workbench", term_version = 1 },
  { phrase = "typed compiler operation", blocking = true, term_id = "blueprint.typed-compiler-operation", term_version = 1 },
  { phrase = "authoritative workbench state", blocking = true, term_id = "blueprint.authoritative-workbench-state", term_version = 1 },
  { phrase = "stale state remains visible", blocking = true, term_id = "blueprint.workbench-stale-state", term_version = 1 },
  { phrase = "rebuildable projection", blocking = true, term_id = "blueprint.authoritative-workbench-state", term_version = 1 },
  { phrase = "no second source of truth", blocking = true, term_id = "blueprint.operational-workbench", term_version = 1 },
]
+++

# M10 operational workbench

Blueprint Compiler can expose authoritative project state through a
deterministic human-readable operational workbench whose mutations are typed
compiler operations, while provisional, unresolved, and stale state remains
visible and no presentation layer becomes a second source of truth.
