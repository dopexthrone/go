+++
id = "blueprint.failure-classification"
version = 1
status = "locked"
scope = ["blueprint-compiler-m7"]
+++

# Failure classification

The explicit defect class assigned to a failed execution or validation before
repair, retry, or human escalation.

## Exclusions

- Blind retry.
- Treating every failure as an implementation defect.

## Implications

- Classification determines the next bounded state transition.
