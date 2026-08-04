+++
id = "tattoo-ai-os.normalized-event"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Normalized event

A source-system event transformed into a stable internal schema while
preserving enough provenance to identify, reproduce, deduplicate, and verify
the original occurrence.

## Exclusions

- A model summary of a message or event.
- A business-state conclusion.
- An event with lost source provenance.
- A rewritten record that cannot be linked to its origin.
- A duplicate event represented as a new business occurrence.

## Implications

- Normalization does not determine business meaning by itself.
- Reprocessing one source occurrence does not create duplicate effects.
- Source-specific fields may remain without becoming universal fields.
- Schema changes are versioned.
- Raw source evidence remains retrievable or verifiable.
