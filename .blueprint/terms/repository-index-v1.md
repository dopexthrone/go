+++
id = "blueprint.repository-index"
version = 1
status = "locked"
scope = ["blueprint-compiler-m5", "rust-repository"]
+++

# Repository index

A deterministic, Git-backed observation of a supported Rust repository's
workspace members, dependencies, modules, symbols, imports, features,
binaries, configuration, migrations, schemas, tests, ownership boundaries,
commits, and diffs.

## Exclusions

- Model inference treated as repository fact.
- A database-only projection.
- Semantic claims not observed from repository state.

## Implications

- Extraction is reproducible from a known commit.
- Observed facts remain distinct from Codex proposals.
