# ADR-0003: Git-backed semantic source is authoritative

## Status

Accepted.

## Decision

Human-readable files in Git are authoritative. SQLite, when introduced, is a rebuildable projection.

## Rationale

- inspectable by humans and agents;
- versionable and diffable;
- recoverable without a database;
- supports deterministic compilation;
- prevents opaque state from accumulating outside the repository.

## Consequences

- canonical parsing and rendering are core requirements;
- every accepted semantic change appears in Git;
- database-only meaning is forbidden.
