# Blueprint Compiler M10 v1.1.4

This release makes operational loop state and application evidence visible in
the deterministic workbench projection.

## Proven

- initialized `.blueprint/loop/state-v1.json` is projected as typed loop state;
- absent loop state remains explicit as `None`;
- application evidence is loaded only from the compiler-selected evidence
  directory and sorted by operation identity;
- projection serialization remains deterministic;
- no new UI, database, network, or autonomous execution capability was added.

## Validation

- full workspace tests: pass;
- Clippy with `-D warnings`: pass;
- formatting and `git diff --check`: pass;
- compiler version: `1.1.4`;
- operational-state compilation SHA-256: `062a58a42bc45de30f50ac4160cc52529fc0c130c5c2f529dc2537a2318917dc`;
- authoritative workbench projection SHA-256: `6f1dac960f3d164aa51baa055a7b1047b094d701c1df8e78b3a287f7af1d30fd`;
- Cargo.lock SHA-256: `24697bc13dbca0271bd0278bee72405dbc8fa3e367aea4674a035375d0cf8544`;
- semantic closure remains provisional where phrase inventory is incomplete.
