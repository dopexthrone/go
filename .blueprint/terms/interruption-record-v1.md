+++
id = "blueprint.interruption-record"
version = 1
status = "locked"
scope = ["blueprint-compiler-restart-continuation"]
+++

# Interruption record

A canonical Git-backed record that preserves a cycle's exact pre-state hash,
selected next decision, and lifecycle status before work can be interrupted.

## Exclusions

- An inferred description of interrupted work.
- A mutable log without identity or state binding.
- A record that authorizes execution.

## Implications

- The record can be validated after restart.
- It distinguishes pending continuation from an already consumed cycle.
- It is sufficient to detect stale or mismatched state.
