+++
id = "blueprint.outcome-proof-compiler"
version = 1
status = "locked"
scope = ["blueprint-compiler-m3"]
+++

# Outcome and proof-obligation compiler

A deterministic compiler pass that derives typed evidence requirements, proof
obligations, invariants, failure states, counterexamples, and required
behaviours from a semantically compiled outcome while preserving derivation
provenance.

## Exclusions

- Decision ranking or alternative selection.
- Repository indexing or architecture extraction.
- Action-packet creation or Codex execution.

## Implications

- Candidate derivations remain distinct from accepted derivations.
- Unsupported or unobservable claims remain unresolved.
- Output ordering and serialization are deterministic.
