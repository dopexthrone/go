+++
id = "blueprint.invalidation-direction"
version = 1
status = "locked"
scope = ["blueprint-compiler-m1", "graph-edges"]
+++

# Invalidation direction

An explicit edge value selecting whether dependency traversal propagates from the edge's from endpoint to its to endpoint, from its to endpoint to its from endpoint, or not across that relationship.

## Exclusions

- Direction inferred from the relationship label.
- Implicit bidirectional propagation.
- A runtime model choice.

## Implications

- Relationship meaning and dependency causality remain separate.
- Bidirectional invalidation requires two addressable edges.
- Cycle validation operates on the resulting directed propagation arcs.
