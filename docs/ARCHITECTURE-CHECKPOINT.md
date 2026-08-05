# USC architecture checkpoint

Date: 2026-08-04
Status: foundation confirmed; full recursive runtime not yet proven.

## Confirmed foundation

- Git-backed source and evidence remain authoritative.
- Semantic terms are versioned and locked.
- Compiler passes are replaceable and deterministic.
- Graph state, dependency traversal, and invalidation exist.
- Codex integration is outside the domain/compiler core.
- Candidate reasoning and generated code remain non-authoritative until validation.
- UserPromptSubmit now has a valid JSON/degraded-mode boundary in direct and
  repeated synthetic invocation tests; live repeated-window behavior remains
  an integration claim, not a proven fact.
- Outcome-centric rails define the next bounded objective, proof, scope, budget,
  and stop conditions.
- Signed baseline evidence is preserved through
  `blueprint-intent-rails-v0.1.0` and earlier milestone tags.

## Not yet confirmed

These are explicit gates, not hidden assumptions:

- complete decision-bearing phrase inventory;
- mechanical claim-evidence and unknown-preservation gates in USC;
- cross-turn IntentFrame lineage and correction invalidation;
- typed evidence provenance, authority, freshness, and reliability;
- hypothesis → experiment → observation → outcome verification;
- restart/interruption stability across multiple compiler cycles;
- safe self-hosting and real-world outcome improvement.

## Current next objective

Implement the smallest lineage slice:

```text
IntentFrame
→ source turn/context reference
→ responds-to or supersedes reference
→ deterministic correction invalidation
→ stale dependent objective rejection
```

Do not expand provider catalogs, autonomous execution, or Tattoo AI OS
validation until this slice and the P0 evidence/unknown gates are mechanically
verified.
