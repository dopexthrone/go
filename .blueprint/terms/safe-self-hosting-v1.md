+++
id = "blueprint.safe-self-hosting"
version = 1
status = "locked"
scope = ["blueprint-compiler-m9"]
+++

# Safe self-hosting

A release process in which trusted compiler N compiles and validates compiler
N+1 against frozen historical behavior before human approval promotes N+1.

## Exclusions

- Self-modification without differential validation.
- Silent weakening of governing contracts.

## Implications

- The old compiler remains the validation authority until promotion.
