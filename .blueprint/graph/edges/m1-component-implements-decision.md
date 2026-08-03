+++
id = "blueprint.edge.m1-component-implements-decision"
relationship = "IMPLEMENTS"
from_id = "blueprint.component.m1-graph-engine"
from_version = 1
to_id = "blueprint.decision.m1-file-authoritative"
to_version = 1
invalidation = "none"
+++

The graph engine component implements the file-authoritative decision; M1 records the connection without yet authorizing lifecycle propagation across it.
