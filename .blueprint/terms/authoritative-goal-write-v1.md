+++
id = "blueprint.authoritative-goal-write"
version = 1
status = "locked"
scope = ["blueprint-compiler-m2", "goal-lifecycle"]
+++

# Authoritative goal write

A deterministic canonical write of a validated goal record and its derived compilation artifact to compiler-selected repository paths.

## Exclusions

- Caller-selected arbitrary paths.
- Writing a candidate meaning into the locked semantic-term registry.
- Writing before proposal validation.

## Implications

- Goal identity controls both destination paths.
- Invalid proposals leave authoritative bytes unchanged.
- Every accepted write is rebuildable from Git-backed source.
