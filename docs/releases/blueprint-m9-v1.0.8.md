# Blueprint Compiler M9 v1.0.8

This signed M9 follow-up completes the explicit promotion lifecycle and
persists its evidence as a canonical Git-backed record.

## Proven

- frozen corpus coverage names source, goal, graph, decision, action-packet,
  and validator categories;
- an approved candidate transitions deterministically from `Prepared` to
  `Promoted` and then `RolledBack`;
- invalid lifecycle transitions are rejected;
- promotion records round-trip canonically under
  `.blueprint/self-hosting/promotions/`;
- lifecycle transitions remain pure state changes and do not mutate Git,
  tags, or release authority implicitly.

## Release evidence

- parent tag: `blueprint-m9-v1.0.7`;
- package version: `1.0.8`;
- Cargo.lock SHA-256:
  `04ad4113a87e29fabfd5707d5102250ef788795ee04a82948a93f5133a625ac3`;
- workspace test count: 63 passing;
- full workspace tests and clippy with `-D warnings`: passing.
