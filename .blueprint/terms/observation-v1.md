+++
id = "blueprint.observation"
version = 1
status = "locked"
scope = ["blueprint-compiler-novel-claim-lifecycle"]
+++

# Observation

A retained result produced by a bounded experiment and classified against its predicted and falsifying conditions.

## Exclusions

- The original hypothesis.
- An unrecorded model conclusion.
- A success assertion without experiment provenance.

## Implications

- It references one experiment.
- It may match, falsify, or remain inconclusive.
- It is input to outcome verification.
