# Roadmap supersession: Resolution Planner

Status: proposed compiler-core milestone; does not rewrite sealed M0–M11
records.

## Why this exists

The M11 dialogue exposed a capability that must precede domain validation:
the compiler should spend bounded compute resolving compiler questions before
asking a human to supply context. M11 remains a domain-validation milestone;
it must consume this capability rather than define it.

## Milestone order

Historical names remain immutable. The forward roadmap therefore inserts one
new milestone between the existing decision and repository stages:

```text
M3   Outcome and proof-obligation compiler       sealed historical meaning
M4   Decision compiler                            sealed historical meaning
M4.5 Resolution Planner and evidence acquisition new compiler-core milestone
M5   Repository and architecture compiler        existing meaning
M6   Objective and action-packet compiler
M7   Verified Codex execution
M8   Persistent build loop
M9   Safe self-hosting
M10  Operational workbench
M11  Tattoo AI OS vertical validation
M12  Multi-studio validation and hardening
```

This is an additive supersession, not a silent renaming of M4 or M5. A later
roadmap version may present Resolution Planner as a first-class M4 if a new
release explicitly supersedes the historical numbering.

## Compiler boundary

Blueprint Compiler is Codex-native at its interaction and execution boundary,
domain-independent in its semantic and decision core, and provider-extensible
in its capability catalog. The Agentic Operating System owns scheduling,
execution, monitoring, retries, and long-running processes. Humans retain
authority over policy, values, authorization, risk acceptance, and irreversible
decisions.

## Resolution Planner contract

```text
unresolved question
→ question classification
→ authority classification
→ evidence requirements
→ available evidence sources
→ capability candidates
→ resolution strategy
→ resolution budget
→ evidence and counterexamples
→ candidate resolutions
→ consequence trace
→ recommendation
→ human confirmation packet
```

The first pure output is `ResolutionPacket`, containing:

- question and why it matters;
- affected dependency cone;
- question and authority classes;
- evidence sought and obtained;
- source quality and provenance;
- candidate resolutions and counterexamples;
- consequences and unresolved uncertainty;
- compute consumed and budget status;
- recommended resolution;
- requested human action: `Confirm`, `Reject`, `SelectAlternative`,
  `SupplyEvidence`, `Authorize`, or `Defer`.

## Authority routing

Factual, technical, repository-derived, dependency-derived, tool-selection,
economic, and predictive questions are candidates for evidence and bounded
compute. Policy, preference, authorization, value, and irreversible-risk
questions remain human-authority gates. The planner may prepare these packets,
but may not decide them.

## Success measures

Confirmation without material change is a target metric, not a safety rule.
Record confirmation-without-change, correction, rejection, deferral,
unsupported-assumption rate, semantic-hole escape, post-confirmation
invalidation, review time, and compute cost per accepted resolution. A durable
confirmation additionally survives downstream validation without material
correction or invalidation.

## Non-goals

This milestone does not introduce provider integrations, autonomous execution,
SQLite, a broad catalog implementation, M11 studio policies, or a replacement
for human authority. It defines and validates the compiler-side resolution
contract first.
