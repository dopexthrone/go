+++
id = "blueprint.goal.m10-operation-result-projection"
version = 1
status = "draft"
governing_terms = [
  { id = "blueprint.workbench-operation-rejection", version = 1 },
  { id = "blueprint.typed-compiler-operation", version = 1 },
  { id = "blueprint.operational-workbench", version = 1 },
]
decision_phrases = [
  { phrase = "retained typed operation result", blocking = true, term_id = "blueprint.workbench-operation-rejection", term_version = 1 },
  { phrase = "rejected proposal remains visible", blocking = true, term_id = "blueprint.workbench-operation-rejection", term_version = 1 },
  { phrase = "operation results are not authority", blocking = true, term_id = "blueprint.typed-compiler-operation", term_version = 1 },
  { phrase = "deterministic operation-result projection", blocking = true, term_id = "blueprint.operational-workbench", term_version = 1 },
]
+++

# M10 operation-result projection

The workbench projection includes canonically ordered typed operation results,
including rejected proposals, while preserving compiler authority in the
validated source records and never treating projection bytes as executable
permission.
