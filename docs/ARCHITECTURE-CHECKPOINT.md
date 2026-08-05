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
- IntentFrame source provenance, explicit response/supersession lineage,
  correction-driven dependency-cone invalidation, and stale-target rejection
  are mechanically proven.
- Controlled goal sources now prove complete ordered segment coverage; their
  unknown and claim-evidence-presence gates mechanically preserve, block,
  downgrade, or reject state.
- Typed evidence qualification now checks provenance, authority, freshness,
  reliability, and observed-versus-inferred state before claim admission.
- Novel claims now retain falsifiable controls, a bounded experiment, matching
  observation provenance, and a deterministic accepted, rejected, or escalated
  outcome without admitting priors as evidence.
- Signed baseline evidence is preserved through
  `blueprint-intent-rails-v0.1.0` and earlier milestone tags.

## Not yet confirmed

These are explicit gates, not hidden assumptions:

- deterministic ResolutionPacket persistence, dependency-cone validation,
  budget stopping, and escalation;
- restart/interruption stability across multiple compiler cycles;
- safe self-hosting and real-world outcome improvement.

## Current next objective

Compile ResolutionPacket persistence and bounded resolution:

```text
persisted packet
→ dependency-cone validation
→ budget stop | escalation
```

Do not expand provider catalogs, autonomous execution, or Tattoo AI OS
validation until persisted bounded resolution is mechanically verified.
