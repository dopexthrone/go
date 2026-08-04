+++
id = "blueprint.goal.m7-verified-execution"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.execution-record", version = 1 }, { id = "blueprint.failure-classification", version = 1 }, { id = "blueprint.isolated-worktree", version = 1 }, { id = "blueprint.validation-result", version = 1 }, { id = "blueprint.verified-execution", version = 1 }]
decision_phrases = [{ phrase = "execution record", blocking = true, term_id = "blueprint.execution-record", term_version = 1 }, { phrase = "failure classification", blocking = true, term_id = "blueprint.failure-classification", term_version = 1 }, { phrase = "isolated worktree", blocking = true, term_id = "blueprint.isolated-worktree", term_version = 1 }, { phrase = "validation result", blocking = true, term_id = "blueprint.validation-result", term_version = 1 }, { phrase = "verified execution", blocking = true, term_id = "blueprint.verified-execution", term_version = 1 }]
+++

# M7 Verified Codex execution

A compiled action packet can be executed in an isolated Git worktree and accepted or rejected independently of Codex completion claims.
