# Blueprint Compiler M9 v1.0.13

This signed M9 release implements the authorized version-independent trusted
validator bridge.

## Proven

- canonical `TrustedValidatorArtifact` state is independent of package version;
- its hash binds the trusted compiler, candidate, frozen manifest, and
  differential classifications;
- the CLI emits and persists the bridge artifact;
- bridge tampering is rejected deterministically;
- promotion evidence must include the bridge artifact hash.

## Release evidence

- parent tag: `blueprint-m9-v1.0.12`;
- package version: `1.0.13`;
- Cargo.lock SHA-256:
  `e39f8961a022c07f2f8935c407c56f5fdfac23580fca874e773b6a915a8c1c52`;
- workspace test count: 68 passing;
- full workspace tests and clippy with `-D warnings`: passing.
