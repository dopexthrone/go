# Blueprint Compiler M7 v0.8.0

M7 seals the verified-execution contract on top of signed
`blueprint-m6-v0.7.0`.

## Proven

- M7 semantic goal compiled with five locked governing terms;
- immutable execution records with baseline, isolated worktree,
  configuration, commands, candidate commit, lifecycle, and validator detail;
- explicit accepted, rejected, repair, domain-input, architecture, and
  security escalation states;
- deterministic validation authority requiring passing validator results before
  acceptance;
- explicit failure classification before repair or retry;
- allow-listed, non-shell bounded command execution and Git worktree creation;
- no autonomous continuation, production deployment, networking, or workbench.

## Release evidence

- parent tag: `blueprint-m6-v0.7.0`;
- package version: `0.8.0`;
- Cargo.lock SHA-256: `72e65f157bbbc98fe1b3760b1c15428d3071d3e7c5b358d7f7ae2e6297c07915`;
- workspace test count: 50 passing;
- full workspace tests and clippy with `-D warnings`: passing.
