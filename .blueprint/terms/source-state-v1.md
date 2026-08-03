+++
id = "blueprint.source-state"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "semantic-source"]
+++

# Source state

Parsed semantic terms and goals sorted by typed identity and represented canonically for deterministic M0 compilation.

## Exclusions

- Absolute repository paths.
- Filesystem traversal order.
- Git timestamps and uncommitted editor state outside `.blueprint` source.

## Implications

- Terms and goals can be reconstructed from human-readable files.
- The same source state is independent of checkout location.
- Git versions the authoritative files while the compiler consumes typed records.
