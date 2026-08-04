+++
id = "tattoo-ai-os.studio-work-state"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Studio work state

The current reconstructable set of operational facts necessary to determine
what work exists in a studio, who or what owns it, what state it is in, what
blocks it, and which next actions are currently permitted.

## Exclusions

- The entire studio database.
- A model-generated summary without source references.
- Historical data that cannot affect current work.
- Unverified assumptions about what occurred.
- Raw events before normalization and interpretation.

## Implications

- Every material fact has provenance.
- Conflicting facts remain represented as conflict.
- Missing information remains explicit.
- State is scoped to one studio tenant.
- Observed, inferred, and proposed state remain distinct.
