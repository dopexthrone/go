+++
id = "blueprint.action-packet"
version = 1
status = "locked"
scope = ["blueprint-compiler-m6"]
+++

# Action packet

An immutable, source-hash-bound implementation instruction containing the
complete bounded context Codex needs to implement one build objective.

## Exclusions

- Executing Codex.
- Mutating the repository.
- Replacing semantic or architecture authority.

## Implications

- Allowed and forbidden paths are explicit.
- Interfaces, invariants, commands, tests, and non-goals are explicit.
