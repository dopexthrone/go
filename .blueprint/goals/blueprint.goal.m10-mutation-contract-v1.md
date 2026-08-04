+++
id = "blueprint.goal.m10-mutation-contract"
version = 1
status = "draft"
governing_terms = [
  { id = "blueprint.typed-compiler-operation", version = 1 },
  { id = "blueprint.workbench-mutation-proposal", version = 1 },
  { id = "blueprint.workbench-operation-rejection", version = 1 },
  { id = "blueprint.authoritative-workbench-state", version = 1 },
]
decision_phrases = [
  { phrase = "typed mutation proposal", blocking = true, term_id = "blueprint.workbench-mutation-proposal", term_version = 1 },
  { phrase = "deterministic operation rejection", blocking = true, term_id = "blueprint.workbench-operation-rejection", term_version = 1 },
  { phrase = "source-artifact-bound operation", blocking = true, term_id = "blueprint.workbench-mutation-proposal", term_version = 1 },
  { phrase = "rejected proposal leaves authoritative bytes unchanged", blocking = true, term_id = "blueprint.workbench-operation-rejection", term_version = 1 },
  { phrase = "typed compiler operation", blocking = true, term_id = "blueprint.typed-compiler-operation", term_version = 1 },
]
+++

# M10 typed mutation contract

A workbench mutation proposal can be validated as a typed compiler operation,
produce a deterministic accepted or rejected result, and leave authoritative
bytes unchanged when rejected.
