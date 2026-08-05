+++
id = "blueprint.replay-safe-continuation"
version = 1
status = "locked"
scope = ["blueprint-compiler-restart-continuation"]
+++

# Replay-safe continuation

A continuation transition that may be loaded repeatedly but can be consumed at
most once against the exact authoritative pre-state it names.

## Exclusions

- Repeating a mutation after restart.
- Treating an old continuation as current state.
- Idempotence claimed without retained consumption state.

## Implications

- A consumed record cannot select or apply work again.
- A state-hash mismatch rejects continuation.
- Rejection preserves the authoritative state unchanged.
