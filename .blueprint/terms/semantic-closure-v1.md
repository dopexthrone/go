+++
id = "blueprint.semantic-closure"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "goal-compilation"]
+++

# Semantic closure

A bounded statement for one compiled goal that records how many inspected decision-bearing phrases remain unresolved, whether the phrase inventory is proven complete, and what strength of closure may be claimed.

## Exclusions

- A synonym for implementation readiness.
- A claim that zero detected holes proves every decision-bearing meaning resolved.
- An inference about phrases the compiler did not inspect.

## Implications

- Detected hole count and inventory coverage are reported separately.
- Incomplete inventory forces a provisional closure claim.
- Closure state is included in the deterministic goal artifact.
