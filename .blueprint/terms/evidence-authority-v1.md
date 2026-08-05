+++
id = "blueprint.evidence-authority"
version = 1
status = "locked"
scope = ["blueprint-compiler-evidence-qualification"]
+++

# Evidence authority

The typed class of source authorization that determines whether an evidence record may support a particular compiler claim.

## Exclusions

- Source popularity.
- Model confidence.
- A claim that an authorized source is necessarily fresh or reliable.

## Implications

- Claim admission compares required and supplied authority classes.
- Insufficient authority cannot admit a claim.
- Authority remains distinct from provenance and reliability.
