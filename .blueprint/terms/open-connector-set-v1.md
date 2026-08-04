+++
id = "blueprint.open-connector-set"
version = 1
status = "locked"
scope = ["blueprint-compiler-m11"]
+++

# Open connector set

A replaceable set of service connectors a studio may elect to possess and
authorize for a capability, including but not limited to Square, Google
products, Stripe, and Jotform.

## Exclusions

- Permission to implement every connector during one milestone.
- A provider-specific assumption treated as product truth.
- Connector existence as evidence that a workflow is valid.

## Implications

- Connector membership is explicit and versioned.
- Each connector carries source, permission, identity, and failure semantics.
- The compiler can compare candidate connectors before implementation scope is authorized.
