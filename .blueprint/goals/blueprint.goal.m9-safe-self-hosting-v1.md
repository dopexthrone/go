+++
id = "blueprint.goal.m9-safe-self-hosting"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.differential-compilation", version = 1 }, { id = "blueprint.frozen-corpus", version = 1 }, { id = "blueprint.protected-subsystem", version = 1 }, { id = "blueprint.rollback-path", version = 1 }, { id = "blueprint.safe-self-hosting", version = 1 }]
decision_phrases = [{ phrase = "differential compilation", blocking = true, term_id = "blueprint.differential-compilation", term_version = 1 }, { phrase = "frozen corpus", blocking = true, term_id = "blueprint.frozen-corpus", term_version = 1 }, { phrase = "protected subsystem", blocking = true, term_id = "blueprint.protected-subsystem", term_version = 1 }, { phrase = "rollback path", blocking = true, term_id = "blueprint.rollback-path", term_version = 1 }, { phrase = "safe self-hosting", blocking = true, term_id = "blueprint.safe-self-hosting", term_version = 1 }]
+++

# M9 Safe self-hosting

A trusted Blueprint Compiler version can compile and validate a change to itself against frozen historical behavior before human-approved promotion.
