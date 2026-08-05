+++
id = "blueprint.goal.novel-claim-lifecycle"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.bounded-experiment", version = 1 }, { id = "blueprint.claim-escalation", version = 1 }, { id = "blueprint.hypothesis", version = 1 }, { id = "blueprint.observation", version = 1 }, { id = "blueprint.outcome-verification", version = 1 }, { id = "blueprint.typed-evidence-account", version = 1 }]
decision_phrases = [{ phrase = "bounded experiment", blocking = true, term_id = "blueprint.bounded-experiment", term_version = 1 }, { phrase = "claim escalation", blocking = true, term_id = "blueprint.claim-escalation", term_version = 1 }, { phrase = "hypothesis", blocking = true, term_id = "blueprint.hypothesis", term_version = 1 }, { phrase = "observation", blocking = true, term_id = "blueprint.observation", term_version = 1 }, { phrase = "outcome verification", blocking = true, term_id = "blueprint.outcome-verification", term_version = 1 }, { phrase = "typed evidence account", blocking = true, term_id = "blueprint.typed-evidence-account", term_version = 1 }]
+++

# Novel claim experiment lifecycle

A novel compiler claim follows a typed hypothesis, bounded experiment, observation, and outcome-verification lifecycle that accepts, rejects, or escalates the claim without treating priors as evidence.
