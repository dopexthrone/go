+++
id = "blueprint.rollback-path"
version = 1
status = "locked"
scope = ["blueprint-compiler-m9"]
+++

# Rollback path

An explicit, verified route from an untrusted candidate compiler release back
to the prior trusted signed baseline.

## Exclusions

- Assuming Git history alone proves operational rollback.
- Promoting a candidate without a tested fallback.

## Implications

- Release evidence names the trusted baseline and restoration procedure.
