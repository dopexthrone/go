+++
id = "blueprint.edge.m1-goal-constrains-decision"
relationship = "CONSTRAINS"
from_id = "blueprint.goal.m1-typed-graph-invalidation"
from_version = 1
to_id = "blueprint.decision.m1-file-authoritative"
to_version = 1
invalidation = "from_to"
+++

The M1 goal bounds the file-authoritative architecture decision, so a goal change makes that decision stale.
