+++
id = "blueprint.stop-condition"
version = 1
status = "locked"
scope = ["blueprint-compiler-m8"]
+++

# Stop condition

An authoritative state or validation result that forbids selecting another
objective until a named human or compiler action resolves it.

## Exclusions

- Treating an empty queue as permission to invent work.
- Ignoring semantic, security, or authorization boundaries.

## Implications

- Stop reasons are explicit and persisted.
