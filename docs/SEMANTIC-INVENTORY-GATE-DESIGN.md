# Controlled semantic-inventory gate design

## Bounded outcome

For a controlled goal source, the compiler must prove complete segment coverage,
preserve every unresolved decision-bearing segment, and keep unsupported claims
from controlling compilation.

## Ontology

```text
ControlledGoalSource
└── ordered non-empty SourceSegment[]
    ├── Context
    ├── Decision { blocking, term? }
    └── Claim { blocking, term?, evidence: qualifying | missing }

compile
→ complete inventory
→ semantic holes and resolved phrases
→ per-claim admission: accepted | downgraded | rejected | unresolved
→ controlled readiness
```

Segment concatenation is the source text. Thus no source bytes can be omitted,
overlapped, or silently reclassified by the compiler. The representation does
not claim to discover decision-bearing prose outside this controlled boundary.

## Gates

- Empty inventories or segments are rejected.
- Missing or unknown decision/claim term references become explicit holes.
- Blocking holes block readiness; non-blocking holes remain residue.
- A qualifying-evidence claim with a resolved term is accepted.
- A missing-evidence claim is downgraded when non-blocking and rejected when
  blocking; neither may control compiled state.

Typed authority, provenance, freshness, and reliability of qualifying evidence
remain the following objective. This objective models only whether qualifying
evidence is present at the admission boundary.

## Topology

```text
blueprint-domain: controlled-source and admission types
        ↓
blueprint-engine: pure inventory compiler and canonical artifact bytes
```

No changes are made to legacy goal-source parsing, M2 MCP input, persistence,
networking, or execution. Legacy sources remain explicitly `incomplete`.
