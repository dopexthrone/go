+++
id = "blueprint.human-authority-boundary"
version = 1
status = "locked"
scope = ["blueprint-compiler-m8"]
+++

# Human authority boundary

An explicit condition under which a domain, architecture, security, or
authorization decision must be supplied or approved by a human before progress.

## Exclusions

- Model confidence as authorization.
- Implicit approval from prior execution.

## Implications

- Boundary crossings stop the loop and preserve the unresolved state.
