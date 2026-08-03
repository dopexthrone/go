# Blueprint Compiler M1 v0.2.0 provenance

- Release tag: `blueprint-m1-v0.2.0`
- Git commit: target commit of the signed annotated release tag
- Parent boundary: signed tag `blueprint-m0-v0.1.0`
- Compiler version: `0.2.0`
- Graph artifact SHA-256: `5677d4a5a6e64af2edabe4e4d1ece191f0e2c9b49fbb90fadb5abc5bd7a72ab0`
- Signed M0 artifact reproduced: `f554c476ade44621a09b9e59621014cac155283aacbd7ef4f4f2d48135a862f4`
- Rust toolchain: `rustc 1.91.1 (ed61e7d7e 2025-11-07) (Homebrew)`
- Cargo: `cargo 1.91.1 (Homebrew)`
- Cargo.lock SHA-256: `12dc5fe079583e7ac067a2e70f5e2c64f51e9ae4fd1f923af395f81930980ef4`
- Test count: 31
- M0 commit: `a224d351466ad6b08cd7be855a82b812c37aea5e`
- Seed baseline commit: `f3f1e95b86ebce47137336a7ef176f87ad685782`
- Seed manifest hash preserved by signed M0 boundary: `587513c4ecc80dae1162a9802a286a7fbbd253b992d6df0874cda4887e21c09c`

The signed annotated tag preserves the exact Git commit by object reference. Verify both
milestone boundaries with:

```sh
git tag -v blueprint-m0-v0.1.0
git tag -v blueprint-m1-v0.2.0
git rev-parse blueprint-m1-v0.2.0^{commit}
```

## Exact reference cone

```text
blueprint.transitive-invalidation@1
├── blueprint.goal.m1-typed-graph-invalidation@1
└── blueprint.decision.m1-file-authoritative@1
```

The invalidated graph artifact marks only those two nodes stale. The stale compilation gate
rejects either as a selected target.

## Semantic closure boundary

```json
{
  "detected_holes": 0,
  "inventory_status": "incomplete",
  "closure_claim": "provisional"
}
```

This remains the M0 distinction: no unresolved meaning was found within phrases the compiler
knew to inspect. Phrase-inventory completeness is not claimed.

## Scope proved

M1 proves typed file-authoritative graph state, deterministic graph serialization, explicit
dependency traversal, exact transitive invalidation, bounded graph queries, and an enforceable
stale-target gate. The mutation-restoration test also proves the M1 binary preserves signed M0
artifact reproducibility.

M1 does not prove graph discovery, graph completeness, automatic changed-root detection,
revalidation, model-assisted graph construction, SQLite, MCP, `/goal`, embeddings, UI, or
improved Codex one-shot accuracy.
