+++
id = "blueprint.validation-result"
version = 1
status = "locked"
scope = ["blueprint-compiler-m7"]
+++

# Validation result

An independent deterministic outcome for one validator, identifying the
obligation or contract checked and its pass or failure evidence.

## Exclusions

- Model confidence.
- A single aggregate without validator detail.

## Implications

- Acceptance requires all applicable validation results to pass.
