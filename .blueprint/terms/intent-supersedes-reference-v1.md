+++
id = "blueprint.intent-supersedes-reference"
version = 1
status = "locked"
scope = ["blueprint-compiler-lineage", "intent-compilation"]
+++

# Intent supersedes reference

An explicit, addressable reference from a correcting IntentFrame to the prior IntentFrame whose applicable interpretation, scope, or requested outcome it replaces.

## Exclusions

- An implicit replacement inferred from chronology or language similarity.
- A response reference that retains the prior frame's applicability.
- A reference to a frame absent from authoritative state.

## Implications

- The referenced frame is the exact root for correction-driven invalidation.
- Only nodes in the root's declared dependency cone become stale.
- The superseding frame and superseded frame remain reconstructable as lineage residue.
