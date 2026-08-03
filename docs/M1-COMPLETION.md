# M1 completion report

- Status: complete
- Version: `0.2.0`
- Verified: 2026-08-03
- Branch: `feat/m1-typed-graph`
- M0 boundary: signed tag `blueprint-m0-v0.1.0`

## Trusted outcome evidence

The repository compiles 25 semantic-term nodes, two goal nodes, and nine explicit M1 nodes with
11 explicit edges into this byte-reproducible graph artifact:

```json
{
  "schema_version": 1,
  "compiler_version": "0.2.0",
  "node_count": 36,
  "edge_count": 11,
  "current_nodes": 36,
  "stale_nodes": 0,
  "artifact_hash": "5677d4a5a6e64af2edabe4e4d1ece191f0e2c9b49fbb90fadb5abc5bd7a72ab0"
}
```

Two independent CLI compilations were compared with `cmp` and were byte-identical. The M1 goal
compiles as `implementation_ready` with zero detected holes, while still reporting
`inventory_status: incomplete` and `closure_claim: provisional`.

## Exact query evidence

| Question | Exact result |
| --- | --- |
| What depends on `blueprint.transitive-invalidation@1`? | `blueprint.goal.m1-typed-graph-invalidation@1`, `blueprint.decision.m1-file-authoritative@1` |
| What is invalid if `blueprint.outcome.m1-exact-invalidation@1` changes? | `blueprint.proof.m1-mutation-restoration@1`, `blueprint.requirement.m1-typed-graph@1`, `blueprint.decision.m1-file-authoritative@1` |
| Which test proves `blueprint.requirement.m1-typed-graph@1`? | `blueprint.evaluation.m1-mutation-restoration@1` |
| Which nodes are unaffected by the selected term change? | 33 exact node references; the changed root and its two dependents are excluded. |

Invalidating from `blueprint.transitive-invalidation@1` produces a different deterministic
artifact with exactly the M1 goal and file-authoritative decision marked stale. Selecting that
decision as a compilation target exits nonzero with:

```text
graph node `blueprint.decision.m1-file-authoritative@1` is stale and cannot compile
```

## Mutation and restoration proof

The repository-level `m1_proof` integration test performs the complete transition in a temporary
copy:

```text
compile unchanged graph twice; bytes equal
        ↓
change one locked upstream semantic-term definition
        ↓
M0 accepted-baseline validation rejects the in-place meaning change
        ↓
M1 graph artifact hash changes
        ↓
dependency cone equals exactly the goal and decision above
        ↓
both and only both become stale; stale compilation is rejected
        ↓
restore the original source bytes
        ↓
original M1 graph artifact bytes return
        ↓
materialize signed M0 source and compile it with the M1 binary
        ↓
M0 artifact f554c476...a862f4 is reproduced
```

The temporary mutation never enters repository source. The configured signing policy remains
untouched.

## Proof audit

| Obligation | Evidence | Result |
| --- | --- | --- |
| Typed graph state | Distinct node, edge, reference, kind, relationship, status, path, hash, and direction types reject unregistered forms. | Proven |
| Exact node anatomy | Every artifact node includes ID, version, type, status, source path, canonical source hash, title, and bounded statement. | Proven |
| Explicit addressable edges | Every edge has a stable ID, exact endpoints, relationship, invalidation direction, source path, and rationale. | Proven |
| Endpoint closure | Missing endpoints, self-edges, duplicate node references, and duplicate edge IDs fail validation. | Proven |
| Prohibited cycles | Directed propagation arcs must admit an acyclic ordering; a cycle test fails as required. | Proven |
| Deterministic graph serialization | Library, CLI, enumeration-order, live `cmp`, and restoration tests produce equal bytes and hashes. | Proven |
| Dependency traversal | Direct and transitive authored arcs produce one sorted, duplicate-free cone excluding the root. | Proven |
| Transitive invalidation | Status changes equal the cone exactly; unreachable nodes remain unchanged. | Proven |
| Stale compilation gate | Engine and CLI tests reject stale selected targets. | Proven |
| Outcome-to-proof connection | Explicit `REQUIRES` and `TESTS` edges support traversal and proof queries. | Proven |
| Signed M0 compatibility | Current M1 binary compiles source materialized from `blueprint-m0-v0.1.0` to the signed M0 hash. | Proven |
| No premature machinery | Dependency scan contains no database, MCP, network runtime, model client, or embedding dependency. | Proven |

## Implemented interfaces

Domain:

- `NodeId`, `EdgeId`, `NodeRef`, `NodeKind`, `Relationship`;
- `NodeStatus`, `InvalidationDirection`, `SourceRef`, `SourceHash`;
- `GraphNode`, `GraphEdge`, `GraphState`, `GraphEdge::propagation_arc`.

Source and validation:

- `parse_graph_node`, `render_graph_node`, `parse_graph_edge`, `render_graph_edge`;
- `load_graph`, with semantic-term and goal nodes derived from canonical M0 records;
- `validate_graph`, including endpoint closure and propagation acyclicity.

Engine:

- `compile_graph`, `canonical_graph_artifact_bytes`, `GraphArtifact`;
- `dependency_cone`, `unaffected_by`, `tests_for`;
- `invalidate_transitively`, `InvalidationResult`, `validate_compilation_targets`.

CLI:

- `blueprint graph compile`;
- `blueprint graph depends-on --changed <node@version>`;
- `blueprint graph unaffected-by --changed <node@version>`;
- `blueprint graph tests-for --requirement <node@version>`;
- `blueprint graph invalidate --changed <node@version> [--target <node@version>]`.

The legacy `blueprint compile` path uses frozen M0 compiler identity `0.1.0`; package version
`0.2.0` cannot silently change the signed M0 artifact identity.

## Validation evidence

Thirty-one tests pass across the five crates. Final gates include:

```sh
cargo metadata --no-deps --format-version 1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo run --quiet --bin blueprint -- --root . term validate
cargo run --quiet --bin blueprint -- --root . goal compile --id blueprint.goal.m1-typed-graph-invalidation
cargo run --quiet --bin blueprint -- --root . graph compile
cmp <(blueprint graph compile) <(blueprint graph compile)
git diff --check
```

Static scans find no `unwrap`, `expect`, `static mut`, database, MCP, network-client, embedding,
or model-client implementation in the Rust workspace.

## Preserved residue

M1 does not prove that the authored graph is correct or complete. In particular:

- graph edges are explicit human-authored claims; the compiler does not discover them;
- the caller supplies the changed root; automatic source-diff admission is not claimed;
- relationship-to-node-kind compatibility rules remain unresolved because the authoritative
  architecture defines the vocabulary but not a complete allowed-endpoint matrix;
- stale-state persistence and revalidation transitions remain later lifecycle work;
- decision-phrase inventory completeness remains unproven and semantic closure provisional;
- consequence depth is limited to explicit authored propagation edges;
- improved Codex one-shot accuracy has not been evaluated.

No implementation decision depends on silently resolving those holes.

## Scope boundary

M1 proves that an explicit file-authoritative graph can be serialized, queried, traversed, and
invalidated deterministically, and that stale state has an enforceable compilation consequence.

M1 does not prove correct graph discovery, model-assisted consequence tracing, automatic
revalidation, a database projection, an MCP surface, `/goal`, embeddings, plugins, a UI, or
improved build accuracy. Those remain outside this milestone.
