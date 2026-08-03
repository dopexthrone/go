+++
id = "blueprint.meaning-change"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "semantic-term-source"]
+++

# Meaning change

A canonical change to a term's title, definition, scope, exclusions, implications, examples, or counterexamples.

## Exclusions

- Collection reordering removed by canonicalization.
- Line-ending normalization.
- Whitespace at structural boundaries.

## Implications

- A locked term meaning change requires a new version.
- Accepted baseline comparison detects an in-place change.
- The prior locked version remains reconstructable.
