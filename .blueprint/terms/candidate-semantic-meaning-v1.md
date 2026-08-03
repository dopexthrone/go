+++
id = "blueprint.candidate-semantic-meaning"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "goal-resolution"]
+++

# Candidate semantic meaning

One decision-bearing phrase paired with an optional exact registered term reference and proposed by Codex for deterministic disposition.

## Exclusions

- A new registered term.
- A meaning accepted by confidence or similarity.
- A phrase silently omitted from the goal artifact.

## Implications

- Exact registered references may be accepted.
- Missing references remain holes.
- Unknown references are rejected as candidates and remain unresolved.
