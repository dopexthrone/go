+++
id = "blueprint.frozen-corpus"
version = 1
status = "locked"
scope = ["blueprint-compiler-m9"]
+++

# Frozen corpus

An immutable, versioned set of historical semantic, graph, decision, packet,
and expected-artifact records used for differential regression.

## Exclusions

- A corpus rebuilt from the candidate before comparison.
- Deleting regressions to make a candidate pass.

## Implications

- Corpus identity and hashes are recorded in release evidence.
