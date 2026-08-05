# IntentFrame lineage design

## Bounded outcome

One IntentFrame must retain an addressable source, explicitly relate to a
prior frame when it responds or supersedes, and make a correction invalidate
only the declared graph dependency cone. A stale dependent objective must be
rejected before compilation.

## Ontology

```text
IntentFrame
├── id: IntentFrameId
├── source: IntentSourceReference
├── lineage: Root | RespondsTo(IntentFrameId) |
│            Supersedes(IntentFrameId, invalidation_root: NodeRef)
└── existing discourse and proof fields
```

`RespondsTo` preserves the prior frame without invalidating it. `Supersedes`
is valid only for a correction with superseding scope and supplies the exact
graph root for existing deterministic invalidation. The root itself remains
current; only its dependency cone becomes stale.

## Topology

```text
blueprint-domain
  typed identifiers and lineage state
        ↓
blueprint-engine
  frame-set validation → correction invalidation → stale-target gate
```

The engine delegates cone traversal and stale-target rejection to the existing
M1 graph primitives. It adds no graph-node kind, persistence format, MCP tool,
or execution capability.

## Proof obligations

- Canonical IntentFrame bytes retain source and lineage.
- Missing, self, and non-correction supersedes references are rejected.
- A correction stales every and only its root's dependent cone.
- A response does not stale its referenced frame or cone.
- A stale dependent objective fails the target gate.
