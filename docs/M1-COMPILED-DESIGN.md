# M1 compiled design: typed graph and transitive invalidation

Status: pre-implementation contract

Compiler target: `0.2.0`

M0 boundary: signed tag `blueprint-m0-v0.1.0`

## Trusted outcome

Blueprint Compiler can represent explicit connecting points as typed, versioned,
file-authoritative nodes and edges; serialize that graph deterministically; answer
bounded dependency queries; and mark exactly the transitive dependents of an
explicitly changed upstream node stale.

M1 does not claim that the compiler discovers the correct graph. Every authoritative
edge remains human-authored source.

## Authorized abilities

M1 adds exactly four abilities:

1. typed graph state;
2. deterministic graph serialization;
3. dependency traversal;
4. transitive invalidation.

SQLite, MCP, networking, `/goal`, embeddings, model-assisted graph construction,
plugins, a UI, and M2 lifecycle automation remain outside the objective.

## Registered meanings

| Decision-bearing phrase | Governing term |
| --- | --- |
| typed graph state | `blueprint.typed-graph-state@1` |
| deterministic graph serialization | `blueprint.deterministic-graph-serialization@1` |
| dependency cone | `blueprint.dependency-cone@1` |
| dependency traversal | `blueprint.dependency-cone@1` |
| transitive invalidation | `blueprint.transitive-invalidation@1` |
| stale node | `blueprint.stale-node@1` |
| stale compilation gate | `blueprint.graph-compilation-gate@1` |
| invalidation direction | `blueprint.invalidation-direction@1` |

The M0 semantic-inventory boundary remains unchanged: this inventory is explicit but
not proven exhaustive, so semantic closure remains provisional.

## Typed anatomy

```text
GraphState
├── nodes: sorted unique GraphNode[]
│   ├── ref: NodeId + positive version
│   ├── kind: NodeKind
│   ├── status: current | stale
│   ├── source: repository-relative SourceRef
│   └── source_hash: SHA-256 of canonical source bytes
└── edges: sorted unique GraphEdge[]
    ├── id: EdgeId
    ├── relationship: Relationship
    ├── from: exact NodeRef
    ├── to: exact NodeRef
    └── invalidation: from_to | to_from | none
```

The supported `NodeKind` and `Relationship` values are the complete initial sets in
`architecture/04-node-edge-model.md`. The M1 roadmap lists a required subset; the
architecture document supplies the already-authoritative superset. Supporting that
superset in the enums does not authorize later-milestone behavior.

Semantic-term and goal nodes are derived from the canonical M0 source records. Other
node kinds are explicit Markdown/TOML records beneath `.blueprint/graph/nodes`.
Edges are explicit Markdown/TOML records beneath `.blueprint/graph/edges`. This avoids
duplicating authoritative term and goal meaning while keeping every edge addressable.

## Invalidation law

Relationship meaning and invalidation direction are separate fields. An edge label
therefore cannot silently imply causality.

```text
from_to: change(from) makes to a direct dependent
to_from: change(to) makes from a direct dependent
none:    the relationship is queryable but does not propagate staleness
```

Traversal starts from an exact changed `NodeRef`, follows only declared invalidation
arcs, excludes the changed root from its result, visits each dependent once, and
returns canonical `NodeRef` order. Transitive invalidation changes only those returned
nodes from `current` to `stale`. Unreachable nodes are byte-for-byte unchanged.

The directed propagation graph must be acyclic. This rejects an invalidation model in
which a change can become its own downstream consequence. A symmetric semantic
relationship may exist, but bidirectional invalidation requires two explicit edges and
will be rejected when those arcs form a cycle.

## Graph validation

Compilation rejects:

- duplicate node references or edge IDs;
- missing edge endpoints;
- self-edges;
- repository-escaping or absolute source paths;
- source hashes that do not match the canonical source bytes loaded for a node;
- prohibited dependency cycles;
- compilation targets whose status is `stale`.

Node IDs, edge IDs, versions, node kinds, relationships, statuses, paths, and
invalidation directions are typed. Canonical ordering is independent of filesystem or
input enumeration order.

## Crate topology

```text
blueprint-domain
  owns graph values and invariants expressed by types
        ↓
blueprint-source
  parses/renders graph records and binds canonical source hashes
        ↓
blueprint-validation
  validates references, uniqueness, paths, and propagation acyclicity
        ↓
blueprint-engine
  serializes, traverses, invalidates, queries, and gates stale targets
        ↓
blueprint-cli
  exposes graph compile/query/invalidate as a thin Codex-facing adapter
```

No new crate is justified: graph responsibilities align with the five existing
boundaries, and replaceability of compiler passes remains intact.

## Deterministic artifact

The M1 graph artifact contains:

```text
schema_version
compiler_version
nodes
edges
artifact_hash
```

The hash is lowercase SHA-256 over compact canonical JSON excluding
`artifact_hash`; emitted JSON adds one trailing newline. The signed M0 compile command
continues to use frozen compiler identity `0.1.0`, so M1 package evolution cannot
silently rewrite the M0 artifact.

## Proof obligations

1. Two compilations of identical graph source produce byte-identical artifacts.
2. Reordered source enumeration produces the same artifact and hash.
3. Every edge endpoint resolves to an exact node version.
4. A known upstream semantic-term node has an exact expected dependent cone.
5. Transitive invalidation marks every and only node in that cone stale.
6. A stale target cannot compile.
7. `depends-on`, `invalid-if`, `tests-for`, and `unaffected-by` queries return exact,
   canonically ordered results.
8. Mutating one upstream semantic term in an isolated source copy changes the M1 graph
   artifact, while the expected dependent cone remains exact.
9. Restoring the source reproduces both the pre-mutation graph artifact and the signed
   M0 artifact hash `f554c476ade44621a09b9e59621014cac155283aacbd7ef4f4f2d48135a862f4`.

## Exit boundary

Passing M1 proves explicit graph state can preserve and invalidate authored connecting
points deterministically. It does not prove graph discovery, consequence depth beyond
authored edges, semantic inventory completeness, or improved Codex one-shot accuracy.
