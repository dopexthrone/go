+++
id = "blueprint.observed-repository-fact"
version = 1
status = "locked"
scope = ["blueprint-compiler-m5", "rust-repository"]
+++

# Observed repository fact

A repository property extracted from a known Git commit using deterministic
source inspection and recorded with its source path and commit identity.

## Exclusions

- A semantic relationship proposed by Codex.
- An inference without source evidence.
- A fact detached from its commit.

## Implications

- Facts can be rebuilt and compared after a source change.
- Proposals require explicit acceptance before governing decisions.
