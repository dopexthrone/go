+++
id = "blueprint.workbench-authority-gate"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench authority gate

A deterministic precondition check that permits a typed workbench mutation to
update one compiler-owned record only when its source artifact hash, target,
lifecycle transition, and milestone scope match current authoritative state.

## Exclusions

- Model confidence or user-interface intent.
- A write performed before validation.
- A stale proposal silently rebased onto newer state.

## Implications

- Failed preconditions preserve authoritative bytes.
- The exact failed gate is recorded as typed evidence.
- Applying an accepted proposal remains bounded to its declared target.
