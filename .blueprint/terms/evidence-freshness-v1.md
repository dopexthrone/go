+++
id = "blueprint.evidence-freshness"
version = 1
status = "locked"
scope = ["blueprint-compiler-evidence-qualification"]
+++

# Evidence freshness

The typed temporal state of an evidence record relative to the claim's declared currentness requirement.

## Exclusions

- Authority of the source.
- A wall-clock timestamp without a declared requirement.
- An assumption that new evidence is reliable.

## Implications

- Claim admission compares required and supplied freshness states.
- Evidence that does not meet the requirement cannot admit a current claim.
- Freshness remains explicit when evidence is retained as residue.
