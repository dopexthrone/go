# Blueprint Compiler M0 v0.1.0 provenance

- Release tag: `blueprint-m0-v0.1.0`
- Git commit: target commit of the signed annotated release tag
- Compiler version: `0.1.0`
- Artifact SHA-256: `f554c476ade44621a09b9e59621014cac155283aacbd7ef4f4f2d48135a862f4`
- Rust toolchain: `rustc 1.91.1 (ed61e7d7e 2025-11-07) (Homebrew)`
- Cargo: `cargo 1.91.1 (Homebrew)`
- Cargo.lock SHA-256: `8d715fac3f30d99605ef294e57900474193e16077c45b30f843d5c330fa6de39`
- Test count: 19
- Seed baseline commit: `f3f1e95b86ebce47137336a7ef176f87ad685782`
- Seed manifest SHA-256: `587513c4ecc80dae1162a9802a286a7fbbd253b992d6df0874cda4887e21c09c`

The signed annotated tag preserves the exact Git commit by object reference; placing that
commit's own hash inside its tree would be circular. Verify the boundary with:

```sh
git tag -v blueprint-m0-v0.1.0
git rev-parse blueprint-m0-v0.1.0^{commit}
```

## Semantic closure boundary

```json
{
  "detected_holes": 0,
  "inventory_status": "incomplete",
  "closure_claim": "provisional"
}
```

This means no unresolved meaning was found within the phrases M0 knew to inspect. It does not
claim that the goal contains no unresolved decision-bearing meaning.

## Scope proved

M0 proves deterministic semantic-source and desired-outcome compilation, locked-term baseline
validation, explicit hole preservation, bounded readiness, fixed replaceable pass order, and
reproducible canonical hashing without model involvement.

M0 does not prove correct graph discovery, deep consequence tracing, dependent-decision
invalidation, or improved Codex one-shot accuracy.

## Pre-boundary lineage

Artifact `39c70b1d5e6c742e9fada47875d649e81a28ed97142b18eff54407ebefe4af56`
was the first reproducible candidate state. It was superseded before the signed release boundary
because it did not expose incomplete phrase-inventory coverage in the artifact.
