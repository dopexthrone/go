+++
id = "blueprint.goal.typed-evidence-qualification"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.evidence-authority", version = 1 }, { id = "blueprint.evidence-freshness", version = 1 }, { id = "blueprint.evidence-provenance", version = 1 }, { id = "blueprint.evidence-reliability", version = 1 }, { id = "blueprint.observation-state", version = 1 }, { id = "blueprint.observed-repository-fact", version = 1 }, { id = "blueprint.typed-evidence-account", version = 1 }]
decision_phrases = [{ phrase = "evidence authority", blocking = true, term_id = "blueprint.evidence-authority", term_version = 1 }, { phrase = "evidence freshness", blocking = true, term_id = "blueprint.evidence-freshness", term_version = 1 }, { phrase = "evidence reliability", blocking = true, term_id = "blueprint.evidence-reliability", term_version = 1 }, { phrase = "observed repository fact", blocking = true, term_id = "blueprint.observed-repository-fact", term_version = 1 }, { phrase = "observed versus inferred state", blocking = true, term_id = "blueprint.observation-state", term_version = 1 }, { phrase = "typed evidence account", blocking = true, term_id = "blueprint.typed-evidence-account", term_version = 1 }, { phrase = "typed evidence provenance", blocking = true, term_id = "blueprint.evidence-provenance", term_version = 1 }]
+++

# Typed evidence qualification

A compiler claim can be admitted only through typed evidence that records provenance, authority, freshness, reliability, and whether the claim state is observed or inferred.
