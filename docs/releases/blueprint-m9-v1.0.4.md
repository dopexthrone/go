# Blueprint Compiler M9 v1.0.4

This signed M9 follow-up makes the trusted-version bootstrap proof repeatable
from a clean checkout on top of `blueprint-m9-v1.0.3`.

## Proven

- `scripts/m9-bootstrap-proof.sh` rebuilds the trusted M8 compiler and current
  candidate from Git sources;
- historical M8 and current M9 M0/M1 outputs are compared byte-for-byte;
- the script exercises a changed-candidate negative differential path;
- temporary candidate changes are not committed or promoted.

## Release evidence

- parent tag: `blueprint-m9-v1.0.3`;
- package version: `1.0.4`;
- Cargo.lock SHA-256:
  `829204d21aafad5e5c9b023e174d79a724648b4c0a0ce09b327521c4121e4e89`;
- bootstrap script: `scripts/m9-bootstrap-proof.sh`;
- workspace test count: 60 passing;
- full workspace tests and clippy with `-D warnings`: passing.
