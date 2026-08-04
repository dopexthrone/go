+++
id = "blueprint.authoritative-workbench-state"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Authoritative workbench state

The Git-backed semantic, graph, decision, objective, execution, validation,
and milestone records from which every workbench projection is rebuilt.

## Exclusions

- Cached or database-only state.
- Rendered presentation bytes as authority.
- Unrecorded session memory.

## Implications

- Projection rebuilds are deterministic.
- Missing records remain visible as absent or unresolved.
- SQLite and network projections remain forbidden in M10.
