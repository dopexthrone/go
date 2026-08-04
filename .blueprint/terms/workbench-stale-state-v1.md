+++
id = "blueprint.workbench-stale-state"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench stale state

An authoritative record whose governing dependency has been invalidated and
which therefore cannot be presented as current or used by a consequential
operation.

## Exclusions

- A hidden warning.
- A model confidence value.
- A record that is merely old but remains dependency-valid.

## Implications

- Stale status is explicit in projections.
- Operations requiring current state reject stale inputs.
- The affected dependency cone remains inspectable.
