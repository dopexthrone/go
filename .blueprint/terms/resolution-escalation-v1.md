+++
id = "blueprint.resolution-escalation"
version = 1
status = "locked"
scope = ["blueprint-compiler-resolution-packet"]
+++

# Resolution escalation

A retained non-recommendation outcome naming the next authority or evidence
required when bounded resolution cannot produce a valid recommendation.

## Exclusions

- A recommendation made without sufficient evidence or authority.
- Automatic execution of an unresolved decision.
- Discarding the unresolved state.

## Implications

- The packet preserves the reason and required next action.
- Human-authority questions remain human-authority gates.
- Escalation is distinct from acceptance and rejection.
