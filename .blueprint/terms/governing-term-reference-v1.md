+++
id = "blueprint.governing-term-reference"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "goal-source"]
+++

# Governing term reference

An exact semantic term ID and version declared by a goal as controlling its compilation.

## Exclusions

- A free-text phrase without registered identity.
- An identifier without a version.
- A term suggestion not declared by the goal.

## Implications

- Missing referenced terms fail governing-term resolution.
- Resolved decision phrases must use governing references.
- The compiled goal records every governing reference.
