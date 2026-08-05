+++
id = "blueprint.intent-correction"
version = 1
status = "locked"
scope = ["blueprint-compiler-lineage", "intent-compilation"]
+++

# Intent correction

An IntentFrame whose declared effect explicitly supersedes a prior frame's applicable interpretation, scope, or requested outcome.

## Exclusions

- Additional context that leaves prior applicable meaning unchanged.
- A caveat that constrains a claim without superseding a prior frame.
- A correction inferred solely from wording similarity.

## Implications

- The corrected prior frame is identified by an explicit supersedes reference.
- The correction is the changed root for deterministic invalidation.
- A correction cannot silently replace unrelated frame meaning.
