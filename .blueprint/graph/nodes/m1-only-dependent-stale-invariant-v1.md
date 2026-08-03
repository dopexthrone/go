+++
id = "blueprint.invariant.m1-only-dependent-stale"
version = 1
kind = "invariant"
status = "current"
+++

# Only dependents become stale

Transitive invalidation changes node status only for the exact dependency cone and leaves the changed root and all unreachable nodes unchanged.
