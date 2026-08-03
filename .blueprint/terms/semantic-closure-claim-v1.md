+++
id = "blueprint.semantic-closure-claim"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "goal-compilation"]
+++

# Semantic closure claim

The strength of conclusion permitted by semantic-closure evidence; `provisional` means only that no unresolved meaning was found within the phrases the compiler knew to inspect.

## Exclusions

- A claim that the goal contains no unresolved decision-bearing meaning.
- A replacement for the detected-hole count.
- A human declaration that overrides inventory evidence.

## Implications

- Incomplete inventory always produces a provisional claim.
- Provisional closure remains explicit even when detected holes equal zero.
- The compiler cannot silently promote provisional closure to complete closure.
