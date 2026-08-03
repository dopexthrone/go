# Blueprint Compiler — Codex Bootstrap Package

This folder is the complete seed context for using Codex to build the first trusted version of **Blueprint Compiler**.

Blueprint Compiler is a Codex-specific project system that converts human knowledge and desired outcomes into:

```text
semantic terms
→ proof obligations
→ invariants
→ decision states
→ architecture consequences
→ bounded implementation actions
→ deterministic validation
→ accepted Git state
```

It is not Tattoo AI OS. Tattoo AI OS is the first serious product to be designed and built with it.

## Start

1. Copy this folder into a new Git repository.
2. Open the repository with Codex CLI.
3. Give Codex the content of [`PROMPT.md`](PROMPT.md), or invoke the installed `/goal` skill once the bootstrap implementation exists.
4. Do not ask Codex to build the complete vision in one pass.
5. The first goal is only the trusted semantic-source and outcome-backcompilation loop described in `milestones/M0.md`.

## Governing architecture

```text
Git-backed semantic source
        ↓
Rust compiler
        ↓
SQLite graph projection
        ↓
compiled decisions
        ↓
bounded action packets
        ↓
Codex execution
        ↓
deterministic validators
        ↓
accepted Git state
```

SQLite is a rebuildable projection. Git-backed semantic records remain authoritative.

## Important distinction

The compiler has two modes:

- **Expansion:** construct the maximum credible possibility space.
- **Commitment:** select the smallest defensible implementation path supported by evidence.

The blueprint defines possibilities. Evidence earns implementation.
