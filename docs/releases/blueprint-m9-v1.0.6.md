# Blueprint Compiler M9 v1.0.6

This signed M9 follow-up adds an explicit human promotion transition on top
of `blueprint-m9-v1.0.5`.

## Proven

- differential eligibility leaves a candidate in `ReviewRequired` state;
- promotion requires an explicit approval operation and evidence;
- protected-subsystem approval remains mandatory;
- `HumanApproved` cannot be constructed from differential success alone;
- invalid or missing approval is rejected deterministically.

## Release evidence

- parent tag: `blueprint-m9-v1.0.5`;
- package version: `1.0.6`;
- Cargo.lock SHA-256:
  `5ac3f825e04a935471acfa7f44ae5a2366b57de43071d5a94d66712b7ce4f530`;
- workspace test count: 62 passing;
- full workspace tests and clippy with `-D warnings`: passing.
