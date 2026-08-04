# M9 exit audit

This is the current evidence boundary for safe self-hosting. M9 remains the
active milestone until every row marked `remaining` has a stronger artifact.

| Requirement | Current evidence | State |
|---|---|---|
| Trusted old compiler reproduces historical behavior | Signed M8 compiler and candidate produce byte-identical M0/M1 outputs; repeatable script | proven for M0/M1 |
| Frozen source, goal, graph, decision, packet, validator categories | Deterministic manifest builder, fixed expected hashes, and per-category mutation tests | proven as fixed expected-artifact corpus |
| Differential semantic/graph/invalidation/validator changes | Immutable hashes, exact category classification, changed-candidate path, and frozen invalidation hash | proven at corpus-contract level |
| Protected subsystem approval | Review validation and explicit human approval transition | proven |
| Signed commit and release | v1.0.0 through v1.0.12 signed and verified | proven |
| Rollback path | Pure `Promoted` to `RolledBack` transition plus `scripts/m9-rollback-proof.sh` isolated Git rehearsal | proven |
| Old compiler validates the new M9 pass | M8 validates preserved M0/M1 behavior; M9 emits a version-independent validator artifact; promotion records bind its hash | trusted-old release-boundary proof remaining |

The architecture decision is resolved by
`docs/M9-TRUSTED-VALIDATOR-DECISION.md`. The remaining work is the trusted-old
release-boundary proof using the emitted bridge artifact. The fixed
expected-artifact corpus and isolated rollback rehearsal are present.
No M10 capability is authorized by this audit.
