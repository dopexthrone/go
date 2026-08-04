+++
id = "tattoo-ai-os.typed-work-item"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Typed work item

A structured representation of an operational obligation, decision, exception,
or blocked workflow condition that requires attention from a human or
authorized agent.

## Exclusions

- A generic notification.
- An informational event requiring no response.
- A free-text note without lifecycle rules.
- A duplicate representation of one unresolved obligation.
- A model suggestion lacking supporting evidence.

## Implications

- Every work-item type defines its lifecycle.
- Items deduplicate by operational obligation, not merely event ID.
- Closure requires resolution evidence.
- Reassignment preserves origin and history.
- One event may create zero, one, or multiple items.
