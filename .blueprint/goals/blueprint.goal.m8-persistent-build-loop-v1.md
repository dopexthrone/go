+++
id = "blueprint.goal.m8-persistent-build-loop"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.bounded-repair-objective", version = 1 }, { id = "blueprint.human-authority-boundary", version = 1 }, { id = "blueprint.persistent-build-loop", version = 1 }, { id = "blueprint.ready-objective", version = 1 }, { id = "blueprint.stop-condition", version = 1 }]
decision_phrases = [{ phrase = "bounded repair objective", blocking = true, term_id = "blueprint.bounded-repair-objective", term_version = 1 }, { phrase = "human authority boundary", blocking = true, term_id = "blueprint.human-authority-boundary", term_version = 1 }, { phrase = "persistent build loop", blocking = true, term_id = "blueprint.persistent-build-loop", term_version = 1 }, { phrase = "ready objective", blocking = true, term_id = "blueprint.ready-objective", term_version = 1 }, { phrase = "stop condition", blocking = true, term_id = "blueprint.stop-condition", term_version = 1 }]
+++

# M8 Persistent build loop

Blueprint Compiler can advance a connected multi-objective build while stopping for materially blocking semantic, architecture, security, authorization, validation, budget, consistency, or scope conditions.
