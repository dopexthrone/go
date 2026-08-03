+++
id = "blueprint.edge.m1-build-requires-evaluation"
relationship = "REQUIRES"
from_id = "blueprint.build.m1-typed-graph"
from_version = 1
to_id = "blueprint.evaluation.m1-mutation-restoration"
to_version = 1
invalidation = "from_to"
+++

The bounded M1 build objective requires its mutation-restoration evaluation to remain matched to the build statement.
