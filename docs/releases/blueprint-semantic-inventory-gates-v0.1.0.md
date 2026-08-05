# Blueprint Compiler semantic inventory gates v0.1.0

This signed objective proves complete semantic inventory and epistemic
admission for controlled goal sources.

- complete coverage is represented by ordered, non-empty segments whose
  concatenation reconstructs all controlled source text;
- each decision or claim segment has an exact term reference or becomes an
  explicit semantic hole;
- blocking unknowns produce `blocked_by_meaning`; non-blocking unknowns remain
  visible residue;
- unsupported non-blocking claims are downgraded and unsupported blocking
  claims are rejected with `blocked_by_evidence`;
- a claim is accepted only with both a resolved term and qualifying evidence
  presence;
- controlled compilation bytes are deterministic;
- governing goal: `blueprint.goal.semantic-inventory-gates@1`;
- goal compilation artifact:
  `1af4eb3874b8a1d96c3a7e80ae34b9b740e39b5cfae75292c4a66265a291d9c4`;
- validation: `cargo fmt --check`, `cargo clippy --workspace --all-targets --
  -D warnings`, `cargo test --workspace`, and `blueprint-cli term validate`.

The gate does not claim automatic semantic discovery from arbitrary prose. It
also does not evaluate evidence provenance, authority, freshness, reliability,
or observed-versus-inferred state; those are the next objective.
