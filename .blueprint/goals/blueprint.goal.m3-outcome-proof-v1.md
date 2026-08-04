+++
id = "blueprint.goal.m3-outcome-proof"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.goal-outcome-trust", version = 1 }, { id = "blueprint.outcome-proof-compiler", version = 1 }, { id = "blueprint.typed-evidence-account", version = 1 }]
decision_phrases = [{ phrase = "goal outcome can be trusted", blocking = true, term_id = "blueprint.goal-outcome-trust", term_version = 1 }, { phrase = "outcome and proof-obligation compiler", blocking = true, term_id = "blueprint.outcome-proof-compiler", term_version = 1 }, { phrase = "typed, reviewable evidence account", blocking = true, term_id = "blueprint.typed-evidence-account", term_version = 1 }]
+++

# M3 Outcome and proof-obligation compiler

Given a compiled goal, Blueprint Compiler can derive a typed, reviewable account of what evidence must exist for the goal outcome to be trusted.
