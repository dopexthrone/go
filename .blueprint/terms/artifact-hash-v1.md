+++
id = "blueprint.artifact-hash"
version = 1
status = "locked"
scope = ["blueprint-compiler-m0", "compilation-artifact"]
+++

# Artifact hash

The lowercase SHA-256 digest of the canonical artifact payload excluding the hash field itself and including the compiler version.

## Exclusions

- A signature or trust decision.
- A digest containing timestamps or absolute paths.
- A hash of non-canonical source bytes.

## Implications

- Equal canonical payloads have equal recorded hashes.
- The hash algorithm and input boundary are inspectable.
- Hash equality does not replace semantic validation.
