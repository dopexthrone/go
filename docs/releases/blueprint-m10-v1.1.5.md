# Blueprint Compiler M10 v1.1.5

This release exposes retained typed workbench operation results in the
deterministic projection.

## Proven

- rejected proposals remain visible as typed evidence;
- operation results are loaded only from the compiler-selected Git-backed
  operations directory;
- ordering is canonical by operation identity;
- projection data does not grant write or execution authority;
- missing operation evidence is represented as an empty collection;
- no UI, SQLite, network, or autonomous continuation was introduced.

## Validation

- full workspace tests: pass;
- Clippy with `-D warnings`: pass;
- formatting and `git diff --check`: pass;
- operation-result compilation SHA-256: `b4c8b312e977a9de9032a878c402290869922bbdc71d2748a6439ca6d462f86e`;
- authoritative workbench projection SHA-256: `b5ff863f04277cfd88370befa5e83ad063bb9a509ea0df3062f070d644905876`;
- Cargo.lock SHA-256: `31a48f5d5d8a5df8e1b9e48ef979013fd43144e45d019f2ee32260da7d905422`;
- semantic closure remains provisional where phrase inventory is incomplete.
