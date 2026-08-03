+++
id = "blueprint.edge.m1-build-produces-execution"
relationship = "PRODUCES"
from_id = "blueprint.build.m1-typed-graph"
from_version = 1
to_id = "blueprint.execution.m1-reference-proof"
to_version = 1
invalidation = "from_to"
+++

The M1 build objective produced the recorded reference proof execution after its deterministic gates passed.
