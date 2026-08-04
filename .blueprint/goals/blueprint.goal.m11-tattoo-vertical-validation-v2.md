+++
id = "blueprint.goal.m11-tattoo-vertical-validation"
version = 2
status = "draft"
governing_terms = [
  { id = "blueprint.desired-outcome", version = 1 },
  { id = "blueprint.typed-evidence-account", version = 1 },
  { id = "blueprint.validation-result", version = 1 },
  { id = "blueprint.completion-evidence", version = 1 },
  { id = "blueprint.studio-selected-source-authority", version = 1 },
  { id = "blueprint.open-connector-set", version = 1 },
  { id = "blueprint.blocking-question", version = 1 },
  { id = "blueprint.candidate-semantic-meaning", version = 1 },
]
decision_phrases = [
  { phrase = "real tattoo studio operational workflow", blocking = true },
  { phrase = "studio-selected source authority", blocking = true, term_id = "blueprint.studio-selected-source-authority", term_version = 1 },
  { phrase = "open connector set", blocking = true, term_id = "blueprint.open-connector-set", term_version = 1 },
  { phrase = "compiler-assisted semantic resolution", blocking = true, term_id = "blueprint.blocking-question", term_version = 1 },
  { phrase = "candidate service alternatives", blocking = true, term_id = "blueprint.candidate-semantic-meaning", term_version = 1 },
  { phrase = "studio work state", blocking = true },
  { phrase = "neglected or unresolved work", blocking = true },
  { phrase = "typed work item", blocking = true },
  { phrase = "bounded approved action", blocking = true },
  { phrase = "human approval", blocking = true },
  { phrase = "business outcome verification", blocking = true },
  { phrase = "identity resolution", blocking = true },
  { phrase = "normalized event", blocking = true },
  { phrase = "workflow state", blocking = true },
  { phrase = "permission boundary", blocking = true },
  { phrase = "audit history", blocking = true },
  { phrase = "failure recovery", blocking = true },
]
+++

# M11 Tattoo AI OS vertical validation, authority-open revision

Blueprint Compiler derives and validates one complete operational workflow for
a real tattoo studio while keeping the connector set open. The studio selects
which services it elects to connect and authorize for each capability; possible
services include Square, Google products, Stripe, and Jotform. The compiler
discovers and frames the remaining materially blocking questions and proposes
candidate alternatives, but preserves human authority over studio policy.
