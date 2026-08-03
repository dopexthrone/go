+++
id = "blueprint.desired-outcome"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "goal-source"]
+++

# Desired outcome

An observable repository or runtime state that must become trustworthy and from which proof obligations are derived backward.

## Exclusions

- A feature list.
- A model preference.
- An implementation task without a trust condition.

## Implications

- Compilation preserves the source outcome statement.
- Proof obligations precede implementation features.
- Readiness does not itself prove the outcome occurred.
