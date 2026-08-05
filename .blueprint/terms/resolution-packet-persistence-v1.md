+++
id = "blueprint.resolution-packet-persistence"
version = 1
status = "locked"
scope = ["blueprint-compiler-resolution-packet"]
+++

# ResolutionPacket persistence

A Git-backed canonical record of one validated ResolutionPacket, written at an
addressable deterministic path and able to reload without changing its meaning.

## Exclusions

- In-memory state that cannot be reconstructed from the repository.
- A packet written before validation.
- A second database authority.

## Implications

- Canonical bytes and the authoritative path are retained.
- Reloaded state must equal the validated packet.
- Persistence failure does not imply packet acceptance.
