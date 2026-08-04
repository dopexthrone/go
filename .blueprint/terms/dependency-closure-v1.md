+++
id = "blueprint.dependency-closure"
version = 1
status = "locked"
scope = ["blueprint-compiler-m6"]
+++

# Dependency closure

The exact transitive set of semantic, decision, architecture, repository, and
validation records required for an objective to be complete.

## Exclusions

- Model-inferred dependencies without provenance.
- Unbounded repository context.

## Implications

- Missing closure blocks action-packet compilation.
- Stale closure cannot authorize a new action.
