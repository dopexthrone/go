# AGENTS.md

## Semantic term contract

A semantic term is a word or phrase whose meaning has been sufficiently resolved within a context that it can be reused without reopening its interpretation.

Every decision-bearing phrase must resolve to a registered term version before it controls implementation. Preserve unresolved meanings as explicit semantic holes.

Required behaviour:

1. Treat locked term versions as immutable.
2. Use registered definitions rather than likely general meanings.
3. Never silently broaden, narrow, merge, or substitute a registered term.
4. Never convert uncertainty into meaning; convert it into an explicit unresolved value.
5. Record which term versions govern every compiled decision and action.
6. Create a new term version when meaning changes.
7. Report contradictions between task language and registered terms.
8. Do not use examples as if they were the complete definition.
9. Respect exclusions and required implications.
10. No implementation decision may depend on an untraceable phrase.

## Build discipline

1. Start from trusted outcomes and proof obligations, not features.
2. A generated code change is a proposal until deterministic validation passes.
3. Do not invent requirements to complete a task.
4. Do not alter architecture outside the active objective.
5. Do not add speculative abstractions.
6. Prefer strong types and explicit state transitions.
7. Preserve replaceability of compiler passes.
8. Keep Codex-specific integration outside the domain and compiler core.
9. Do not introduce a database before file-authoritative semantics are proven.
10. Do not claim completion unless all required commands pass.

## Code quality

- No `unwrap` or `expect` outside tests and documented process-startup invariants.
- No hidden global mutable state.
- Public types document their invariant, not merely their name.
- Pure functions for domain and compilation logic where practical.
- Typed errors at subsystem boundaries.
- Canonical ordering for deterministic artifacts.
- Tests target invariants and observable contracts, not incidental implementation.

## Pragmatic intent and proof discipline

1. Interpret user intent across the active conversation and authoritative project state; do not reduce a correction to isolated token matching.
2. Treat epistemic caveats as boundaries on a requested capability, not as substitutes for the capability or its engineering proof.
3. When engineering work is requested, produce the smallest implementation and deterministic evidence that can prove its testable claims.
4. If a world-facing claim cannot yet be proven, compile the missing evidence acquisition, experiment, or validation objective instead of repeating the caveat.
5. Preserve the distinction between semantic validity, empirical truth, and business usefulness in every compiled artifact.
