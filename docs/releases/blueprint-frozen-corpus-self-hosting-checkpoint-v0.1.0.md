# Blueprint Compiler frozen-corpus self-hosting checkpoint v0.1.0

This signed checkpoint closes the eighth compiler gate.

- trusted frozen corpus entries are immutable validation input;
- candidate bytes produce deterministic persisted differential evidence;
- byte-identical candidates are eligible for review, while every frozen-category
  mutation blocks review;
- the trusted-validator bridge binds trusted compiler, manifest, candidate, and
  differential identity and rejects tampering;
- promotion requires explicit human approval and retains rollback evidence;
- no automatic promotion or external execution is introduced;
- governing goal: `blueprint.goal.frozen-corpus-self-hosting-checkpoint@1`;
- repeated compilation hash:
  `0a9a57387ab08616f9ac562307fb946ab253a59fa97e7bf7409ac48c4c48aeca`.
