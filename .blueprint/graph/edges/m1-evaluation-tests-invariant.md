+++
id = "blueprint.edge.m1-evaluation-tests-invariant"
relationship = "TESTS"
from_id = "blueprint.evaluation.m1-mutation-restoration"
from_version = 1
to_id = "blueprint.invariant.m1-only-dependent-stale"
to_version = 1
invalidation = "none"
+++

The exact-cone assertions test that only declared dependents become stale.
