+++
id = "tattoo-ai-os.bounded-approved-action"
version = 1
status = "draft"
scope = ["blueprint-compiler-m11"]
+++

# Bounded approved action

An immutable operational command whose target, scope, parameters, authority,
expected effect, failure behavior, and validation conditions are fully
specified and which has received all required approvals.

## Exclusions

- A general instruction such as “handle this client.”
- An approved action whose parameters later changed.
- An unbounded agent objective.
- A recommendation.
- An action lacking an identifiable target.
- A permission grant without a concrete command.

## Implications

- Stale source state rejects execution when meaning changes.
- Repeated execution does not duplicate effects.
- The executor may not expand scope.
- Material changes require new action and approval.
- Technical completion does not prove business outcome.
