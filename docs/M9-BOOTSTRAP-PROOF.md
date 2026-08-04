# M9 bootstrap proof

This proof compares a compiler built from the signed `blueprint-m8-v0.9.0`
tag (trusted compiler) with the current M9 candidate. Both compilers were run
against the same Git-backed source trees using the existing deterministic CLI
commands:

```text
blueprint --root <tree> compile
blueprint --root <tree> graph compile
```

The trusted compiler was built from the signed M8 source tree. The candidate
was built from the current workspace. The resulting canonical output files
were hashed with SHA-256.

## Historical M8 source corpus

| Artifact | Trusted M8 | Candidate | Result |
|---|---|---|---|
| M0 semantic compile | `085d35031c88ed4d2f102189ba468ea10110aac8b467f72b02bdd4fe1e2b02f1` | `085d35031c88ed4d2f102189ba468ea10110aac8b467f72b02bdd4fe1e2b02f1` | byte-identical |
| M1 graph compile | `d8cceffb76ca94786a1c8bd63fdfa4cc6d7b1c1507f3db9a468bce3cad5097c3` | `d8cceffb76ca94786a1c8bd63fdfa4cc6d7b1c1507f3db9a468bce3cad5097c3` | byte-identical |

## Current M9 source corpus

| Artifact | Trusted M8 | Candidate | Result |
|---|---|---|---|
| M0 semantic compile | `4adfd1fc266a176354a6c7ac0385402afc9f62dbaa8d0ba441fdb12c0dd9d96f` | `4adfd1fc266a176354a6c7ac0385402afc9f62dbaa8d0ba441fdb12c0dd9d96f` | byte-identical |
| M1 graph compile | `a85ed863d507841d78dce2c3e387d02044828868c9c5de30b539ec4baeff4feb` | `a85ed863d507841d78dce2c3e387d02044828868c9c5de30b539ec4baeff4feb` | byte-identical |

This proves trusted-version differential compatibility for the exercised M0
and M1 corpus. The promotion, protected-subsystem, and category-level gates
are covered by the lifecycle, CLI, and engine evidence below; this table alone
does not claim the full M9 exit.

## Negative differential path

A temporary candidate compiler changed only the frozen M0 compiler identity
from `0.1.0` to `0.1.1`. Against the same signed M8 source tree:

| Artifact | Trusted M8 | Changed candidate | Result |
|---|---|---|---|
| M0 semantic compile | `085d35031c88ed4d2f102189ba468ea10110aac8b467f72b02bdd4fe1e2b02f1` | `4c71bfc7760a06bb33c203887ae2711dfaaf7a4f0370d67cdb1addc7dbd3ab70` | difference detected |

The temporary candidate was not committed or promoted. This proves the
differential gate has an observable negative path as well as the identical
output path.

## Frozen corpus coverage

The deterministic corpus contract covers each required historical category:

| Category | Git-backed source class |
|---|---|
| source | goal/source records |
| goal | semantic compilation artifacts |
| graph | typed graph artifacts |
| decision | compiled decision kernels |
| action packet | bounded implementation packets |
| validator | independent validation results |

The engine test `frozen_corpus_covers_all_m9_artifact_categories_deterministically`
builds this manifest in two source orders and compares the resulting candidate
outputs. The manifest remains immutable: candidate output cannot rewrite the
trusted hashes, and extra, duplicate, missing, or changed artifacts make the
differential report ineligible for promotion.

The engine test `every_frozen_category_mutation_is_reported_and_blocks_review`
mutates each category independently and verifies that exactly that artifact is
classified as `output_difference_requires_review` while the report becomes
ineligible.

The test `frozen_expected_artifacts_match_historical_hashes` also freezes
canonical SHA-256 values for source, semantic, graph, invalidation, decision,
action-packet, and validator records. These expected hashes are checked
directly; they are not regenerated from the candidate during comparison.

## Promotion and rollback evidence

An eligible differential report still remains `ReviewRequired`. The explicit
human approval operation produces `HumanApproved` review evidence, which can be
recorded as a `Prepared` promotion containing the candidate commit and signed
release tag. Separate pure transitions record `Promoted` and then
`RolledBack`; neither transition performs Git mutation. Canonical promotion
records are persisted under `.blueprint/self-hosting/promotions/`, preserving
the rollback reference and the approval evidence in the Git-backed state.

The CLI command

```text
blueprint --root <trusted-root> self-host verify \
  --candidate-root <candidate-root> \
  --candidate-compiler <identity> --persist
```

loads the trusted manifest, rejects unsafe source paths, reads the candidate
artifacts, emits the canonical differential report, and optionally persists it
under `.blueprint/differential/`. Its integration proof covers both an
eligible byte-identical candidate and a changed candidate requiring review.

With `--bridge`, the same command emits the version-independent
`TrustedValidatorArtifact` under `.blueprint/self-hosting/validator-v1.json`.
The artifact binds its own hash to the trusted manifest and differential
classification; promotion records retain that validator-artifact hash.

The release-boundary script `scripts/m9-trusted-bridge-proof.sh` builds the
trusted M8 and candidate compilers, verifies M0/M1 byte identity, asks the
candidate to emit the bridge artifact, checks its schema and self-hash with
version-independent tooling, and proves a changed candidate becomes
review-required.

The isolated `scripts/m9-rollback-proof.sh` rehearsal creates trusted and
candidate commits, checks out the candidate, then restores the exact trusted
commit recorded as the rollback reference. It verifies that candidate-only
files disappear and the restored worktree is clean.
