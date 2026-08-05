# Blueprint Compiler typed evidence qualification v0.1.0

This signed objective qualifies supplied evidence before it may admit a claim.

- evidence retains identity, source provenance, authority, freshness,
  reliability, and observed-or-inferred state;
- explicit claim requirements set minimum authority, freshness, reliability,
  and observation state;
- missing provenance, insufficient qualification, and observation mismatches
  are retained as deterministic rejection reasons;
- only a fully qualified record admits a claim;
- this objective does not fetch evidence, run experiments, or claim world truth;
- governing goal: `blueprint.goal.typed-evidence-qualification@1`;
- validation: formatting, warning-denying Clippy, all workspace tests, and
  semantic-term validation.
