+++
id = "tattoo-ai-os.audit-history"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Audit history

An append-only, ordered, attributable record of material business-state
changes, proposals, decisions, approvals, executions, failures, corrections,
and recoveries.

## Exclusions

- General application logs.
- Full conversational transcripts by default.
- Mutable current-state records.
- Unattributed change histories.
- Debug output without business relevance.
- Model explanations not tied to actual state changes.

## Implications

- Entries cannot be silently rewritten or deleted.
- Corrections create new entries.
- AI proposals and human approvals remain distinguishable.
- History reconstructs why a state exists.
- Sensitive information is minimized while accountability remains.
