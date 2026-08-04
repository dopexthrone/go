+++
id = "blueprint.protected-subsystem"
version = 1
status = "locked"
scope = ["blueprint-compiler-m9"]
+++

# Protected subsystem

A compiler subsystem whose changes require explicit human approval because
they can weaken semantic authority, validation, security, acceptance, or
signing contracts.

## Exclusions

- Implicit approval from passing tests.
- Candidate self-approval.

## Implications

- Protected changes produce an explicit approval stop condition.
