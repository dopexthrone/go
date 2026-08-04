+++
id = "blueprint.goal.m6-objective-action-packet"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.action-packet", version = 1 }, { id = "blueprint.build-objective", version = 1 }, { id = "blueprint.completion-evidence", version = 1 }, { id = "blueprint.dependency-closure", version = 1 }, { id = "blueprint.execution-budget", version = 1 }, { id = "blueprint.expected-repository-delta", version = 1 }, { id = "blueprint.reversibility", version = 1 }]
decision_phrases = [{ phrase = "action packet", blocking = true, term_id = "blueprint.action-packet", term_version = 1 }, { phrase = "build objective", blocking = true, term_id = "blueprint.build-objective", term_version = 1 }, { phrase = "completion evidence", blocking = true, term_id = "blueprint.completion-evidence", term_version = 1 }, { phrase = "dependency closure", blocking = true, term_id = "blueprint.dependency-closure", term_version = 1 }, { phrase = "execution budget", blocking = true, term_id = "blueprint.execution-budget", term_version = 1 }, { phrase = "expected repository delta", blocking = true, term_id = "blueprint.expected-repository-delta", term_version = 1 }, { phrase = "reversibility", blocking = true, term_id = "blueprint.reversibility", term_version = 1 }]
+++

# M6 Objective and action-packet compiler

Blueprint Compiler can convert trusted compiled project state into the smallest complete Codex implementation action without reopening product or architecture design.
