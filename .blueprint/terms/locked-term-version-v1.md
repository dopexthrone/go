+++
id = "blueprint.locked-term-version"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "semantic-term-source"]
+++

# Locked term version

A semantic term whose canonical record must remain present, remain locked, and remain canonically equal at the same ID and version when compared with an accepted baseline registry.

## Exclusions

- A draft term.
- A new version carrying changed meaning.
- Formatting differences erased by canonicalization.

## Implications

- In-place canonical changes fail validation.
- Removal or unlocking fails validation.
- The caller explicitly selects the accepted baseline registry.
