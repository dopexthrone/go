+++
id = "blueprint.budget-stopping"
version = 1
status = "locked"
scope = ["blueprint-compiler-resolution-packet"]
+++

# Budget stopping

A deterministic resolution outcome that prevents a recommendation when any
ResolutionPacket budget dimension has been exhausted.

## Exclusions

- Continuing a resolution after a limit is reached.
- Treating budget exhaustion as supporting evidence.
- A silent retry with a new budget.

## Implications

- The stopped dimension is explicit evidence.
- The packet cannot recommend a consequential action.
- Resolution must escalate or be recompiled under a new authority.
