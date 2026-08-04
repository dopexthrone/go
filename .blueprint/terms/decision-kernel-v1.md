+++
id = "blueprint.decision-kernel"
version = 1
status = "locked"
scope = ["blueprint-compiler-m4"]
+++

# Decision kernel

The complete typed evidence and constraint surface required to judge one
decision: question, scope, governing terms, hard constraints, soft criteria,
measurements, thresholds, alternatives, evidence, assumptions, risks,
consequences, reversibility, proof obligations, validation tests, selection,
and rationale.

## Exclusions

- A preference without evidence.
- A selected alternative whose kernel tests were not run.
- A mutable conversation transcript.

## Implications

- Kernel expansion caused by an alternative is reapplied to every alternative.
- The selected alternative remains traceable to the kernel and its sources.
