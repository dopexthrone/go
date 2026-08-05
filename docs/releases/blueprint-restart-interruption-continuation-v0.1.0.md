# Blueprint Compiler restart/interruption continuation v0.1.0

This signed objective proves replay-safe restart continuity.

- a continuation record binds a stable cycle ID, pre-state hash, and selected
  loop decision before interruption;
- restart revalidates both the state hash and decision instead of using
  transcript context;
- a successful resume consumes its record, and repeat consumption is rejected;
- stale state rejects its pending continuation without changing state;
- records round-trip through `.blueprint/continuations/`;
- two independent cycles prove stable selection and single consumption;
- this objective does not execute work or authorize a consequential action;
- governing goal: `blueprint.goal.restart-interruption-continuation@1`;
- repeated compilation hash:
  `42c5eaa1b385cfd2c832deec6d23b771215f27e1e9fc4aae24198a6027f02b23`.
