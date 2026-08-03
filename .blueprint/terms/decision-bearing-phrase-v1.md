+++
id = "language.decision-bearing-phrase"
version = 1
status = "locked"
scope = ["blueprint-compiler"]
+++

# Decision-bearing phrase

A word or phrase whose interpretation can change an action, architecture choice, constraint, permission, evaluation, expected output, or implementation boundary.

## Exclusions

- Stylistic wording that cannot change a project decision.
- Non-operative commentary.
- A registered semantic term whose meaning is already fixed for the active scope.

## Implications

- It must resolve before consequential compilation.
- If unresolved, it becomes a semantic hole.
- Its affected decisions must be recorded.
