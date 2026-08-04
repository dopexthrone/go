# Blueprint Compiler M4 v0.5.0 provenance

- Release tag: `blueprint-m4-v0.5.0`
- Parent boundary: signed tag `blueprint-m3-v0.4.0`
- Compiler version: `0.5.0` milestone boundary
- M2 MCP compiler identity remains frozen at `0.3.0`
- Cargo.lock SHA-256: `87ab90b15a7c15b7890ae99d9067b76c1165c594dfb7fe530fc1835d929e3035`
- Validation test count: 44

## M4 proof

M4 adds a typed decision kernel with lifecycle states:

```text
Discovered → Framing → BlockedByMeaning → ExploringAlternatives
→ Evaluating → Compiled → Implemented → Validating → Validated
```

Side states are `Invalidated`, `Superseded`, and `Rejected`.

The kernel preserves governing terms, hard constraints, soft criteria,
measurements, thresholds, alternatives, evidence, assumptions, risks,
consequences, reversibility, proof obligations, validation tests, selected
alternative, and rationale. It rejects malformed kernels and selected
alternatives that violate hard constraints or have not passed kernel tests.

The chair-rental proof compares payment-only, payment-plus-check-in, and
payment-plus-accountable-confirmation alternatives, rejecting payment-only and
compiling:

```text
payment received
AND
(check-in recorded OR manager confirmation recorded)
```

Consequences are preserved for occupancy, reconciliation, remote visibility,
disputes, cancellation, data sources, and validation tests. Canonical decision
bytes and Git-backed round-trip loading are tested deterministically.

## Scope boundary

M5 repository indexing, architecture extraction, M6 action packets, M7 Codex
execution, SQLite, networking, and autonomous continuation remain outside this
release.
