+++
id = "blueprint.resolution-budget"
version = 1
status = "locked"
scope = ["blueprint-compiler-resolution-packet"]
+++

# Resolution budget

The finite tokens, wall-clock time, tool calls, and external cost permitted to
resolve one ResolutionPacket, together with the same dimensions consumed.

## Exclusions

- An unbounded investigation.
- A budget inferred after work finishes.
- Authority to exceed a packet limit.

## Implications

- Every dimension is validated against its declared maximum.
- Reaching a limit produces a deterministic non-recommendation outcome.
- Budget state is retained with the packet.
