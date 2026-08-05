+++
id = "blueprint.claim-evidence-gate"
version = 1
status = "locked"
scope = ["blueprint-compiler-epistemic-gates", "controlled-goal-source"]
+++

# Claim evidence gate

A deterministic admission gate that prevents a claim from controlling compilation unless its declared evidence satisfies the claim's required evidence state; an unsupported claim is explicitly downgraded or rejected.

## Exclusions

- Model confidence as evidence.
- A claim accepted because it appears in source text.
- Detailed provenance, authority, freshness, or reliability evaluation.

## Implications

- Every evaluated claim has an observable admission disposition.
- Unsupported claims cannot become accepted compiler input.
- Rich evidence assessment remains a later typed-evidence concern.
