+++
id = "blueprint.goal-compilation-artifact"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "goal-lifecycle"]
+++

# Goal compilation artifact

A versioned deterministic record containing one goal compilation, candidate dispositions, derived proof and evidence records, assumptions, affected nodes, blocking questions, and a content hash.

## Exclusions

- A code-generation plan.
- A claim of complete semantic closure when phrase inventory is incomplete.
- A mutable conversation transcript.

## Implications

- Identical accepted source produces identical artifact bytes.
- Blocking questions and semantic holes remain visible.
- Artifact provenance can be reviewed independently of the model.
