+++
id = "blueprint.goal.m4-decision-compiler"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.decision-compiler", version = 1 }, { id = "blueprint.decision-kernel", version = 1 }, { id = "blueprint.decision-preference", version = 1 }, { id = "blueprint.decision-validity", version = 1 }]
decision_phrases = [{ phrase = "complete typed decision kernel", blocking = true, term_id = "blueprint.decision-kernel", term_version = 1 }, { phrase = "decision compiler", blocking = true, term_id = "blueprint.decision-compiler", term_version = 1 }, { phrase = "decision preference", blocking = true, term_id = "blueprint.decision-preference", term_version = 1 }, { phrase = "decision validity", blocking = true, term_id = "blueprint.decision-validity", term_version = 1 }]
+++

# M4 Decision compiler

Blueprint Compiler can select an implementable alternative only after defining what makes the decision valid and preferable.
