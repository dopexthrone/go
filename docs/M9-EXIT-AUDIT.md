# M9 exit audit

This is the current evidence boundary for safe self-hosting. M9 remains the
active milestone until every row marked `remaining` has a stronger artifact.

| Requirement | Current evidence | State |
|---|---|---|
| Trusted old compiler reproduces historical behavior | Signed M8 compiler and candidate produce byte-identical M0/M1 outputs; repeatable script | proven for M0/M1 |
| Frozen source, goal, graph, decision, packet, validator categories | Deterministic manifest builder and per-category mutation tests | contract proven; historical materialization remaining |
| Differential semantic/graph/invalidation/validator changes | Immutable hashes, exact category classification, changed-candidate path | contract proven; end-to-end corpus diff remaining |
| Protected subsystem approval | Review validation and explicit human approval transition | proven |
| Signed commit and release | v1.0.0 through v1.0.10 signed and verified | proven |
| Rollback path | Pure `Promoted` to `RolledBack` transition with trusted rollback reference | state transition proven; operational rollback rehearsal remaining |
| Old compiler validates the new M9 pass | M8 validates preserved M0/M1 behavior; candidate validates M9 lifecycle and CLI | end-to-end trusted-old validation remaining |

The remaining work must materialize the historical category artifacts, run the
trusted compiler against the candidate release boundary, rehearse rollback in
an isolated Git state, and preserve the resulting hashes and classifications.
No M10 capability is authorized by this audit.
