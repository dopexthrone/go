+++
id = "blueprint.term-version"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0"]
+++

# Term version

A positive 32-bit integer that forms exact semantic-source identity together with a stable term or goal identifier.

## Exclusions

- Compiler package version.
- Source-control commit identity.
- Version zero.

## Implications

- Exact references contain both ID and version.
- Meaning changes select a new positive version.
- Version zero is rejected at the typed boundary.
