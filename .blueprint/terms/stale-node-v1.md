+++
id = "blueprint.stale-node"
version = 1
status = "locked"
scope = ["blueprint-compiler-m1", "graph-lifecycle"]
+++

# Stale node

A graph node whose previously compiled meaning or evidence may no longer be valid because an explicit upstream dependency changed.

## Exclusions

- A deleted node.
- Proof that the node is incorrect.
- A status assigned merely because another unrelated node changed.

## Implications

- The node remains addressable and residue-preserving.
- Stale state blocks compilation where current graph state is required.
- Revalidation or a later lifecycle milestone is required to return it to current.
