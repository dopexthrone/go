+++
id = "blueprint.required-definition-fields"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "semantic-term-source"]
+++

# Required definition fields

The M0 semantic-term record fields ID, version, status, non-empty scope, title, definition, exclusions, and implications.

## Exclusions

- Examples and counterexamples, which are optional.
- Filesystem metadata.
- Model-generated confidence.

## Implications

- Empty required fields fail deterministic validation.
- Missing exclusions or implications fail source parsing.
- Optional examples cannot substitute for the complete definition.
