+++
id = "blueprint.workbench-mutation-proposal"
version = 1
status = "locked"
scope = ["blueprint-compiler-m10"]
+++

# Workbench mutation proposal

A typed request to change one compiler-owned record, bound to the exact
authoritative source artifact it was formed from and carrying an explicit
operation identity, target, and requested transition.

## Exclusions

- An arbitrary path write.
- A UI event treated as authority.
- A mutation that omits its source artifact or target.

## Implications

- A proposal can be rejected without changing authoritative bytes.
- Accepted disposition does not itself authorize execution outside the typed compiler operation that validated it.
- The proposal is deterministic and replayable from its serialized fields.
