+++
id = "blueprint.goal.intent-frame-lineage"
version = 2
status = "draft"
governing_terms = [{ id = "blueprint.dependent-objective", version = 1 }, { id = "blueprint.desired-outcome", version = 1 }, { id = "blueprint.intent-correction", version = 1 }, { id = "blueprint.intent-frame", version = 1 }, { id = "blueprint.intent-response-reference", version = 1 }, { id = "blueprint.intent-source-reference", version = 1 }, { id = "blueprint.intent-supersedes-reference", version = 1 }, { id = "blueprint.source-state", version = 1 }, { id = "blueprint.stale-node", version = 1 }, { id = "blueprint.transitive-invalidation", version = 1 }]
decision_phrases = [{ phrase = "IntentFrame", blocking = true, term_id = "blueprint.intent-frame", term_version = 1 }, { phrase = "correction", blocking = true, term_id = "blueprint.intent-correction", term_version = 1 }, { phrase = "dependent objective", blocking = true, term_id = "blueprint.dependent-objective", term_version = 1 }, { phrase = "desired outcome", blocking = true, term_id = "blueprint.desired-outcome", term_version = 1 }, { phrase = "deterministic invalidation", blocking = true, term_id = "blueprint.transitive-invalidation", term_version = 1 }, { phrase = "responds to reference", blocking = true, term_id = "blueprint.intent-response-reference", term_version = 1 }, { phrase = "source state", blocking = true, term_id = "blueprint.source-state", term_version = 1 }, { phrase = "source turn or context reference", blocking = true, term_id = "blueprint.intent-source-reference", term_version = 1 }, { phrase = "stale dependent objective rejection", blocking = true, term_id = "blueprint.stale-node", term_version = 1 }, { phrase = "supersedes reference", blocking = true, term_id = "blueprint.intent-supersedes-reference", term_version = 1 }]
+++

# IntentFrame lineage and correction invalidation

Implement the smallest bounded lineage slice: an IntentFrame records its source turn or context reference, may respond to or supersede an explicit prior frame, deterministically invalidates the affected dependent objective cone after a correction, and rejects a stale dependent objective.
