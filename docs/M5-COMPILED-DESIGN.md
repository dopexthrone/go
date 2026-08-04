# M5 compiled design

Status: sealed milestone; semantic gate closed and repository/architecture
compiler contract verified.

Source goal: `.blueprint/goals/blueprint.goal.m5-repository-architecture-v1.md`

Compilation artifact:

```text
5f40db223088968f97f45705571ab8572e03935c6dd218279cea9d1879cd4496
```

## Governing terms

| phrase | registered meaning |
| --- | --- |
| `repository index` | `blueprint.repository-index@1` |
| `repository and architecture compiler` | `blueprint.architecture-compiler@1` |
| `observed repository fact` | `blueprint.observed-repository-fact@1` |
| `architecture boundary` | `blueprint.architecture-boundary@1` |

The compiled goal reports zero holes within its inspected inventory while
retaining provisional closure because phrase coverage is not exhaustive.

## Bounded architecture

```text
blueprint-domain
    repository facts, typed index, architecture nodes, and relationships

blueprint-source
    deterministic Cargo/Rust extraction and Git-backed serialization

blueprint-engine
    existing graph cone and invalidation primitives
```

The first objective does not add SQLite, a graph database, repository mutation,
networking, model inference, action packets, or Codex execution.

## First objective evidence

The Rust extractor records workspace members, Cargo dependencies, modules,
symbols, imports, features, binaries, configuration, migrations, schemas,
tests, ownership boundaries, and the supplied commit identity. Every fact is
source-traceable and marked deterministic observation provenance.

Architecture snapshots derive component, module, and test-boundary nodes plus
provenance-bearing `OWNS` relationships. Index and snapshot bytes are canonical,
sorted, and hash-addressed. Tests rebuild the same temporary Rust repository
twice and require byte-identical output.

The repository change-cone query connects changed compiled decisions to observed
modules, interfaces, tests, migrations, forbidden paths, unaffected components,
and parallel conflicts. The exact cone is deterministic and source-traceable;
architecture nodes in the graph cone are separately queryable.
