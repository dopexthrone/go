+++
id = "blueprint.restart-continuation"
version = 1
status = "locked"
scope = ["blueprint-compiler-restart-continuation"]
+++

# Restart continuation

Reconstruction of the next compiler cycle solely from a persisted continuation
record and current authoritative state after an interruption or process restart.

## Exclusions

- Reconstructing work from transcript memory.
- Selecting an objective without revalidating its pre-state.
- Reapplying a completed continuation.

## Implications

- The record binds the authoritative pre-state hash and next decision.
- Reloading identical state produces the identical continuation decision.
- A changed or stale state stops rather than silently resumes.
