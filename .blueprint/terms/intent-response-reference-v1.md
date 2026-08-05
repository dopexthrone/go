+++
id = "blueprint.intent-response-reference"
version = 1
status = "locked"
scope = ["blueprint-compiler-lineage", "intent-compilation"]
+++

# Intent response reference

An explicit, addressable reference from one IntentFrame to a prior IntentFrame to which it replies without replacing that prior frame's applicable meaning.

## Exclusions

- A positional assumption about the preceding transcript turn.
- A reference inferred from similar language.
- A supersedes reference.

## Implications

- Both the responding and referenced frames remain addressable.
- A response reference alone does not invalidate the referenced frame or its dependents.
- A missing referenced frame rejects the lineage declaration.
