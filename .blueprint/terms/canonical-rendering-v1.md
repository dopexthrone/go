+++
id = "blueprint.canonical-rendering"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "semantic-source", "compilation-artifact"]
+++

# Canonical rendering

UTF-8 output with LF line endings, fixed field and section order, sorted set-like collections, normalized structural whitespace, and one trailing newline.

## Exclusions

- Preservation of arbitrary author formatting.
- Filesystem enumeration order.
- Pretty printing whose layout varies by environment.

## Implications

- Parsing and rendering twice produces identical bytes.
- Semantically set-like collection order cannot change artifact identity.
- Unsupported source sections are rejected instead of discarded.
