+++
id = "blueprint.goal.verified-bounded-execution-repair"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.bounded-repair-objective", version = 1 }, { id = "blueprint.execution-record", version = 1 }, { id = "blueprint.failure-classification", version = 1 }, { id = "blueprint.validation-result", version = 1 }, { id = "blueprint.verified-execution", version = 1 }]
decision_phrases = [{ phrase = "bounded repair objective", blocking = true, term_id = "blueprint.bounded-repair-objective", term_version = 1 }, { phrase = "deterministic validation", blocking = true, term_id = "blueprint.validation-result", term_version = 1 }, { phrase = "execution record", blocking = true, term_id = "blueprint.execution-record", term_version = 1 }, { phrase = "failure classification", blocking = true, term_id = "blueprint.failure-classification", term_version = 1 }, { phrase = "verified execution", blocking = true, term_id = "blueprint.verified-execution", term_version = 1 }]
+++

# Verified bounded Codex execution and repair classification

A bounded Codex action packet is accepted only after deterministic validation, while every failed validation produces a typed failure classification and one dependency-bounded repair objective.
