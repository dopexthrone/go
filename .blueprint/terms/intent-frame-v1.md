+++
id = "blueprint.intent-frame"
version = 1
status = "locked"
scope = ["blueprint-compiler-lineage", "intent-compilation"]
+++

# IntentFrame

A canonical, addressable record of one intent-source utterance that preserves its source reference, discourse function, epistemic status, scope effect, expected compiler output, proof requirement, proof obligations, and explicit lineage references.

## Exclusions

- A complete conversation transcript.
- An inferred intent not retained from a source utterance.
- Permission for an utterance to execute an implementation action.

## Implications

- Every frame identifies exactly one source turn or context reference.
- A frame may declare response or supersession lineage only through explicit references.
- Canonical serialization preserves the frame's declared source and lineage.
