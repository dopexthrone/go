# Blueprint Compiler M9 v1.0.14

This signed M9 release proves the authorized trusted-validator bridge at the
trusted M8 release boundary.

## Proven

- trusted M8 and candidate M0/M1 outputs remain byte-identical;
- the candidate emits a schema-versioned validator artifact;
- fixed tooling verifies the bridge artifact self-hash;
- a changed candidate produces a review-required bridge artifact;
- no candidate output rewrites trusted manifest expectations.

## Release evidence

- parent tag: `blueprint-m9-v1.0.13`;
- package version: `1.0.14`;
- Cargo.lock SHA-256: `cdfbf4689f0fbc6e2bea079c5f4369a20bc0479169a053ed6e205cb999da362f`;
- workspace test count: 68 passing;
- full workspace tests and clippy with `-D warnings`: passing.
- trusted bridge proof: `06d8d66f9f475664b5a057542dd197e13589c60e228d445dbb35ba075181f052`;
- bootstrap proof: trusted M8/current M0 and M1 outputs reproduced;
- rollback proof: isolated promotion and exact trusted commit restoration passed.
