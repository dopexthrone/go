+++
id = "blueprint.verified-one-shot-action"
version = 1
status = "locked"
scope = ["blueprint-compiler", "codex-execution"]
+++

# Verified one-shot action

A bounded action accepted after one Codex execution without semantic correction, architectural repair, hidden dependency discovery, or manual context reconstruction, and whose deterministic acceptance conditions pass.

## Exclusions

- Code produced in one response but repaired later.
- A passing unit test with missing architectural consequences.
- A successful run based on an unresolved assumption.

## Implications

- It is measured by accepted outcomes, not response count.
- Later defects can invalidate its classification.
