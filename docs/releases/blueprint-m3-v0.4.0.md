# Blueprint Compiler M3 v0.4.0 provenance

- Release tag: `blueprint-m3-v0.4.0`
- Parent boundary: signed tag `blueprint-m2-v0.3.0`
- Compiler version: `0.4.0`
- M2 MCP compiler identity remains frozen at `0.3.0`
- Cargo.lock SHA-256: `a09c9c24733cd705253cb34f56cbe7c0932f9ef0a74d7125939653aae559db58`
- Validation test count: 41

## M3 proof

M3 adds a typed outcome-proof contract with deterministic canonical
serialization and explicit provenance:

```text
Outcome
EvidenceRequirement
ProofObligation
Invariant
FailureState
Counterexample
RequiredBehaviour
DerivationRecord
```

Records distinguish deterministic compiler facts, Codex proposals, accepted
human-governed term derivations, rejected or unresolved residue, and
non-numeric confidence classes. Relationships carry the same provenance state.

The compiler derives and persists the complete chair-occupancy corpus:

* every occupied chair has an identified renter;
* the chair and date are known;
* payment state is known;
* attendance is confirmed;
* cancelled rentals are excluded;
* disputed evidence remains visible;
* duplicate source events cannot duplicate occupancy.

Unsupported proof/evidence claims and outcomes without observable or testable
signals remain explicit unresolved residue. Dependent-goal queries filter the
existing transitive graph cone to affected goals only. Typed contracts round-trip
through goal-scoped Git-backed compilation files.

## Scope boundary

M4 decision ranking, M5 repository indexing, M6 action packets, M7 execution,
SQLite, autonomous continuation, and Tattoo AI OS implementation remain outside
this release.
