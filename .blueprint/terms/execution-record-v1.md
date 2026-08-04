+++
id = "blueprint.execution-record"
version = 1
status = "locked"
scope = ["blueprint-compiler-m7"]
+++

# Execution record

An immutable account of one action-packet run, including configuration,
commands, results, candidate commit, and lifecycle transitions.

## Exclusions

- Uncaptured terminal output.
- Retrofitted success claims.

## Implications

- Records are source-hash-bound and independently inspectable.
