+++
id = "blueprint.goal.restart-interruption-continuation"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.interruption-record", version = 1 }, { id = "blueprint.multi-cycle-proof", version = 1 }, { id = "blueprint.persistent-build-loop", version = 1 }, { id = "blueprint.replay-safe-continuation", version = 1 }, { id = "blueprint.restart-continuation", version = 1 }]
decision_phrases = [{ phrase = "interruption record", blocking = true, term_id = "blueprint.interruption-record", term_version = 1 }, { phrase = "multi-cycle proof", blocking = true, term_id = "blueprint.multi-cycle-proof", term_version = 1 }, { phrase = "persistent build loop", blocking = true, term_id = "blueprint.persistent-build-loop", term_version = 1 }, { phrase = "replay-safe continuation", blocking = true, term_id = "blueprint.replay-safe-continuation", term_version = 1 }, { phrase = "restart continuation", blocking = true, term_id = "blueprint.restart-continuation", term_version = 1 }]
+++

# Restart and interruption continuation proof

A compiler cycle persists a deterministic continuation record before interruption, and restart resumes the same next valid cycle without duplicate application or changed selection.
