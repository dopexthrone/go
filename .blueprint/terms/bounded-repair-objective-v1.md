+++
id = "blueprint.bounded-repair-objective"
version = 1
status = "locked"
scope = ["blueprint-compiler-m8"]
+++

# Bounded repair objective

A new objective compiled from one classified validation failure and limited to
the violated obligation and its dependency cone.

## Exclusions

- Blind retry of the previous action.
- Reopening unrelated product or architecture design.

## Implications

- Repair source, scope, and acceptance evidence are explicit.
