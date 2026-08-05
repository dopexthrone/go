+++
id = "blueprint.intent-source-reference"
version = 1
status = "locked"
scope = ["blueprint-compiler-lineage", "intent-compilation"]
+++

# Intent source reference

A stable, addressable reference that identifies the source turn or retained context item from which one IntentFrame was compiled.

## Exclusions

- A raw transcript offset without a stable source identity.
- An invented source identifier.
- A pointer to unretained conversational memory.

## Implications

- A source reference resolves to one retained source item.
- The source item can be inspected independently of the frame's derived interpretation.
- Canonical frame serialization preserves the source reference.
