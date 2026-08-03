# ADR-0002: One modular compiler

## Status

Accepted.

## Decision

Build one compiler executable composed from replaceable compile-time Rust passes.

## Rationale

Separate compilers would duplicate state, validation, and lifecycle rules. Dynamic plugins require an interface stability not yet earned.

## Consequences

- compiler passes implement a shared typed trait;
- pass order is configured and validated;
- domain packs may be added later;
- dynamic loading is deferred;
- no compiler pass may depend directly on Codex.
