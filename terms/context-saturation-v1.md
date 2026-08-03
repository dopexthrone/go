+++
id = "blueprint.context-saturation"
version = 1
status = "locked"
scope = ["blueprint-compiler"]
+++

# Context saturation

A decision-relative state reached when further context expansion is unlikely to change the active decision because all decision-bearing terms, material dependencies, major alternatives, critical assumptions, and validation obligations are represented.

## Exclusions

- Exhaustive documentation of the entire project.
- Maximum context-window usage.
- A fixed node count.

## Implications

- Saturation must always name the decision for which it is claimed.
- Expansion stops when additional structure has low decision value.
