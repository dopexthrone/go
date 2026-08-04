+++
id = "blueprint.goal.m5-repository-architecture"
version = 1
status = "draft"
governing_terms = [{ id = "blueprint.architecture-boundary", version = 1 }, { id = "blueprint.architecture-compiler", version = 1 }, { id = "blueprint.observed-repository-fact", version = 1 }, { id = "blueprint.repository-index", version = 1 }]
decision_phrases = [{ phrase = "architecture boundary", blocking = true, term_id = "blueprint.architecture-boundary", term_version = 1 }, { phrase = "observed repository fact", blocking = true, term_id = "blueprint.observed-repository-fact", term_version = 1 }, { phrase = "repository and architecture compiler", blocking = true, term_id = "blueprint.architecture-compiler", term_version = 1 }, { phrase = "repository index", blocking = true, term_id = "blueprint.repository-index", term_version = 1 }]
+++

# M5 Repository and architecture compiler

Blueprint Compiler can connect project meaning and compiled decisions to an actual Rust repository without treating model inference as authoritative fact.
