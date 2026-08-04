+++
id = "blueprint.isolated-worktree"
version = 1
status = "locked"
scope = ["blueprint-compiler-m7"]
+++

# Isolated worktree

A Git worktree created from a known baseline commit where one action packet may
produce a candidate without contaminating authoritative state.

## Exclusions

- Direct writes to the authoritative worktree.
- Shared mutable execution state.

## Implications

- Baseline commit and workspace identity are recorded.
