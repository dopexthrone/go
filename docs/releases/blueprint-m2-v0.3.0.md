# Blueprint Compiler M2 v0.3.0 provenance

- Release tag: `blueprint-m2-v0.3.0`
- Git commit: target commit of the signed annotated release tag
- Parent boundary: signed tag `blueprint-m1-v0.2.0`
- Compiler version: `0.3.0`
- Representative M2 artifact SHA-256: `1220a2975aef29d3e25a332fef91d0f8ea31b60920ae54f15851e57ec63b6376`
- M0 artifact still reproducible: `f554c476ade44621a09b9e59621014cac155283aacbd7ef4f4f2d48135a862f4`
- M1 graph artifact still reproducible: `5677d4a5a6e64af2edabe4e4d1ece191f0e2c9b49fbb90fadb5abc5bd7a72ab0`
- Rust toolchain: `rustc 1.91.1 (ed61e7d7e 2025-11-07) (Homebrew)`
- Cargo: `cargo 1.91.1 (Homebrew)`
- Cargo.lock SHA-256: `607e061913c7eda98a53f4df8c18f03b784b9782263742b13c4504e9ae359cb5`
- Test count: `35`
- M1 commit: `29da76e730a7cd3d55c45010d3d8a0ae37986eab`
- Seed manifest hash preserved by signed M0 boundary: `587513c4ecc80dae1162a9802a286a7fbbd253b992d6df0874cda4887e21c09c`

The signed annotated tag will preserve the exact Git commit by object reference. Verify all
milestone boundaries with:

```sh
git tag -v blueprint-m0-v0.1.0
git tag -v blueprint-m1-v0.2.0
git tag -v blueprint-m2-v0.3.0
git rev-parse blueprint-m2-v0.3.0^{commit}
```

## Semantic closure boundary

```json
{
  "detected_holes": 0,
  "inventory_status": "incomplete",
  "closure_claim": "provisional"
}
```

## Scope proved

M2 proves a Codex-native typed `/goal` interaction over a local MCP lifecycle server: proposal
capture, deterministic candidate disposition, focused blocking questions, exact-term answers,
versioned goal artifacts, and a complete stop-before-code conversational loop.

M2 does not prove semantic discovery quality, complete phrase inventory, outcome back-engineering,
decision compilation, code generation, autonomous execution, remote MCP, or a database projection.
