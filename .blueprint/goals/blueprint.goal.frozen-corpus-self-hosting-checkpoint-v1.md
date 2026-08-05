+++
id = "blueprint.goal.frozen-corpus-self-hosting-checkpoint"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.differential-compilation", version = 1 }, { id = "blueprint.frozen-corpus", version = 1 }, { id = "blueprint.protected-subsystem", version = 1 }, { id = "blueprint.rollback-path", version = 1 }, { id = "blueprint.safe-self-hosting", version = 1 }]
decision_phrases = [{ phrase = "differential compilation", blocking = true, term_id = "blueprint.differential-compilation", term_version = 1 }, { phrase = "frozen corpus", blocking = true, term_id = "blueprint.frozen-corpus", term_version = 1 }, { phrase = "protected subsystem", blocking = true, term_id = "blueprint.protected-subsystem", term_version = 1 }, { phrase = "rollback path", blocking = true, term_id = "blueprint.rollback-path", term_version = 1 }, { phrase = "safe self-hosting", blocking = true, term_id = "blueprint.safe-self-hosting", term_version = 1 }]
+++

# Frozen-corpus self-hosting checkpoint

A trusted compiler validates a candidate compiler against a frozen corpus, persists a deterministic differential and trusted-validator artifact, and permits promotion only through explicit human approval with a retained rollback path.
