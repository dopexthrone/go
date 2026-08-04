+++
id = "blueprint.goal.m10-operation-application"
version = 1
status = "draft"
governing_terms = [
  { id = "blueprint.workbench-authority-gate", version = 1 },
  { id = "blueprint.workbench-application-evidence", version = 1 },
  { id = "blueprint.workbench-mutation-proposal", version = 1 },
  { id = "blueprint.authoritative-workbench-state", version = 1 },
]
decision_phrases = [
  { phrase = "authority-gated operation application", blocking = true, term_id = "blueprint.workbench-authority-gate", term_version = 1 },
  { phrase = "current authoritative state hash", blocking = true, term_id = "blueprint.workbench-authority-gate", term_version = 1 },
  { phrase = "typed lifecycle transition", blocking = true, term_id = "blueprint.workbench-mutation-proposal", term_version = 1 },
  { phrase = "pre-state and post-state application evidence", blocking = true, term_id = "blueprint.workbench-application-evidence", term_version = 1 },
  { phrase = "stale proposal is rejected without a write", blocking = true, term_id = "blueprint.workbench-authority-gate", term_version = 1 },
]
+++

# M10 authority-gated operation application

An accepted typed workbench proposal can update exactly one compiler-owned
record only when its source hash and lifecycle preconditions match current
authoritative state, while stale or invalid proposals are rejected without a
write and both outcomes produce canonical pre/post evidence.
