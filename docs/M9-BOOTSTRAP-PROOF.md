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
and M1 corpus. It does not yet prove autonomous compiler promotion, protected
subsystem authorization, or the complete M9 historical corpus categories.
