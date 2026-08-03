+++
id = "blueprint.dependency-cone"
version = 1
status = "locked"
scope = ["blueprint-compiler-m1", "dependency-traversal"]
+++

# Dependency cone

The canonically ordered set of distinct nodes reachable from one exact changed node reference by following only explicitly declared invalidation arcs, excluding the changed node itself.

## Exclusions

- Nodes connected only by relationships whose invalidation direction is none.
- The changed root node.
- Nodes guessed from semantic similarity or naming.

## Implications

- Traversal terminates and visits each reachable node once.
- Unreachable nodes are provably outside the cone.
- The same valid graph and changed node produce the same cone.
