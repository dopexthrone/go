+++
id = "blueprint.typed-evidence-account"
version = 1
status = "locked"
scope = ["blueprint-compiler-m3", "outcome-proof"]
+++

# Typed, reviewable evidence account

A canonical set of typed records that connects an outcome to evidence
requirements, proof obligations, invariants, failure states, counterexamples,
and required behaviours, with governing term references and derivation
provenance attached to each record.

## Exclusions

- Unattributed prose notes.
- Accepted facts derived only from model confidence.
- A database-only projection.

## Implications

- Every record has a stable identity and explicit provenance state.
- Candidate and accepted records are distinguishable.
- The account can be serialized and compared byte-for-byte.
