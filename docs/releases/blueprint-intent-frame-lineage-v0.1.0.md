# Blueprint Compiler IntentFrame lineage v0.1.0

This signed objective implements and proves the smallest cross-turn lineage
slice.

- `IntentFrame` now has a typed frame ID and retained source reference;
- lineage is explicit: `Root`, `RespondsTo`, or `Supersedes` with an exact
  invalidation root;
- only a correcting, superseding frame can trigger invalidation;
- correction invalidation delegates to the existing exact dependency-cone
  primitive and preserves unrelated nodes;
- stale dependent objectives are rejected through the named target gate;
- missing lineage references and self-references are rejected;
- canonical invalidated graph output remains byte-stable under source order
  changes;
- governing goal: `blueprint.goal.intent-frame-lineage@2`;
- governing terms: `blueprint.intent-frame@1`,
  `blueprint.intent-source-reference@1`,
  `blueprint.intent-response-reference@1`,
  `blueprint.intent-supersedes-reference@1`, `blueprint.intent-correction@1`,
  and `blueprint.dependent-objective@1`;
- goal compilation artifact:
  `2db503402f8ae34f2a9a43d1fd77ffcaac47cf5c66a5bea88dac426ccc8f14ba`;
- validation: `cargo fmt --check`, `cargo clippy --workspace --all-targets --
  -D warnings`, `cargo test --workspace`, and `blueprint-cli term validate`.

No phrase-inventory, evidence-lifecycle, persistence, execution, or
self-hosting capability is introduced by this objective.
