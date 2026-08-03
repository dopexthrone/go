# M0 completion report

- Status: complete
- Version: 1
- Verified: 2026-08-03
- Branch: `feat/m0-bootstrap`
- Seed baseline: `f3f1e95b86ebce47137336a7ef176f87ad685782`

## Trusted outcome evidence

The repository stores 18 locked semantic terms and one desired outcome in Git-backed
Markdown with TOML front matter. The real source compiles without a model call to a canonical
artifact with:

```json
{
  "schema_version": 1,
  "compiler_version": "0.1.0",
  "pass_order": [
    "validate-registry",
    "resolve-governing-terms",
    "compile-goals"
  ],
  "term_count": 18,
  "goal_count": 1,
  "readiness": "implementation_ready",
  "semantic_closure": {
    "detected_holes": 0,
    "inventory_status": "incomplete",
    "closure_claim": "provisional"
  },
  "artifact_hash": "f554c476ade44621a09b9e59621014cac155283aacbd7ef4f4f2d48135a862f4"
}
```

Two independent CLI compiles were compared with `cmp` and were byte-identical.

## Proof audit

| Obligation | Current evidence | Result |
| --- | --- | --- |
| Stable typed IDs and versions | `blueprint-domain` newtypes reject invalid IDs and version zero. | Proven |
| Required definition fields | Strict source parser and validation reject empty required fields; missing exclusions test passes. | Proven |
| Locked versions immutable | Baseline validator rejects removal, unlocking, and canonical mutation; new-version test passes. | Proven |
| Deterministic human-readable parsing | Repeated typed parse equality and real 18-term source validation pass. | Proven |
| Stable canonical rendering | Term and goal parse-render round trips produce equal bytes. | Proven |
| Governing term references | Exact `TermId` plus `TermVersion` references resolve before goal compilation. | Proven |
| Unknown phrase becomes a hole | Engine test observes a typed `SemanticHole` for an explicit unresolved phrase. | Proven |
| Blocking hole stops readiness | Blocking and non-blocking readiness tests both pass. | Proven |
| Zero detected holes does not claim complete closure | Goal artifact records incomplete inventory and provisional closure independently of readiness. | Proven |
| Same source and compiler produce same hash | Library, CLI integration, enumeration-order, and live `cmp` checks pass. | Proven |
| No model call required | Normal dependency tree contains only local crates, Clap, Serde, TOML, SHA-2, and typed-error dependencies. | Proven |
| Declared pass order and unique IDs | Pipeline order test passes; duplicate pass ID test fails construction as required. | Proven |

## Files created and changed

- Root build and reproducibility: `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `.gitignore`.
- Authoritative source: 18 files in `.blueprint/terms/` and one file in
  `.blueprint/goals/`.
- Domain: `crates/blueprint-domain/Cargo.toml`, `crates/blueprint-domain/src/lib.rs`.
- Source: `crates/blueprint-source/Cargo.toml`, `crates/blueprint-source/src/lib.rs`.
- Validation: `crates/blueprint-validation/Cargo.toml`,
  `crates/blueprint-validation/src/lib.rs`.
- Engine: `crates/blueprint-engine/Cargo.toml`, `crates/blueprint-engine/src/lib.rs`.
- CLI: `crates/blueprint-cli/Cargo.toml`, `crates/blueprint-cli/src/main.rs`,
  `crates/blueprint-cli/tests/cli.rs`.
- Human context and evidence: `docs/M0-COMPILED-DESIGN.md`, this report,
  `tests/README.md`.
- Updated: `README.md` and `MANIFEST.json`; the latter explicitly anchors its original
  35 seed checksums to the untouched baseline commit.

No M1+, Tattoo AI OS, database, MCP, hook, skill, UI, model-client, code-generation, plugin,
or deployment file was added.

## Public types and interfaces

Domain newtypes and records:

- `TermId`, `GoalId`, `PassId`, `TermVersion`;
- `TermStatus`, `GoalStatus`, `TermRef`, `SemanticTerm`;
- `DecisionPhrase`, `GoalSource`, `SemanticHole`, `ResolvedPhrase`;
- `SemanticInventoryStatus`, `SemanticClosureClaim`, `SemanticClosure`;
- `GoalReadiness`, `GoalCompilation`, `ProjectSource`.

Source lifecycle:

- `parse_term`, `parse_goal`, `render_term`, `render_goal`;
- `load_terms_dir`, `load_goals_dir`, `load_project`;
- `initialize_project`, `write_goal`.

Validation:

- `validate_registry`, `validate_goals`, `validate_locked_terms`.

Compiler:

- `CompilerPass`, `CompilationState`, `CompilerContext`, `PassOutput`;
- `CompilerPipeline::new`, `CompilerPipeline::m0`, `CompilerPipeline::execute`;
- `compile_project`, `canonical_artifact_bytes`, `CompilationArtifact`.

CLI:

- `blueprint init`;
- `blueprint term validate [--against <accepted-terms-dir>]`;
- `blueprint goal add`;
- `blueprint goal compile [--id <goal-id>]`;
- `blueprint compile`.

## Compiler pass order

1. `validate-registry`
2. `resolve-governing-terms`
3. `compile-goals`

Pipeline construction rejects duplicate IDs. Artifact formation and hashing happen only after
all three transitions succeed.

## Invariants enforced in code

- Raw term, goal, pass, and version values cannot enter typed state without validation.
- Term identities and goal identities are unique per exact version.
- Required term meaning fields are non-empty and set-like fields contain no duplicates.
- Accepted locked terms cannot be removed, unlocked, or changed canonically in place.
- Goal governing references must exist.
- A resolved phrase may use only a term declared as governing that goal.
- Every unresolved declared phrase survives as a typed hole with cause and blocking state.
- Any blocking hole derives `blocked_by_meaning`; source cannot assert readiness.
- Detected-hole count, phrase-inventory completeness, and closure-claim strength remain
  separate; incomplete inventory always produces provisional closure.
- Source records and set-like fields are sorted before artifact formation.
- Compiler version participates in hash identity; timestamps, paths, randomness, and traversal
  order do not.
- Pass order is explicit and pass identity is unique.

## Tests added

Nineteen tests cover:

- ID and version invariants;
- valid term parsing and stable canonical term rendering;
- missing exclusions;
- stable canonical goal rendering;
- duplicate term identity;
- locked removal, unlocking, and mutation;
- meaning change through a new version;
- unresolved blocking and non-blocking holes;
- zero detected holes remaining incomplete and provisional;
- declared pass order and duplicate pass rejection;
- compiler-version hash participation;
- source-enumeration-order independence;
- library and executable byte/hash determinism;
- CLI initialization and goal-source creation.

## Commands executed

Successful final commands:

```sh
cargo metadata --no-deps --format-version 1
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps
cargo run --quiet -p blueprint-cli -- --root . term validate --against .blueprint/terms
cargo run --quiet -p blueprint-cli -- --root . goal compile --id blueprint.goal.m0-trusted-semantic-source
cargo run --quiet -p blueprint-cli -- --root . compile
cmp <(blueprint compile) <(blueprint compile)
git diff --check
cargo tree --workspace --edges normal
```

Additional deterministic scans verified the 35 baseline manifest hashes, absence of forbidden
M0 dependencies, and absence of `unwrap`, `expect`, or hidden `static mut` in Rust source.

## Unresolved semantic holes

The compiled M0 goal reports zero detected holes within its explicit phrase inventory. It does
not claim that the goal contains no unresolved decision-bearing meaning: inventory status is
`incomplete` and closure claim is `provisional`. These non-blocking design residues remain
explicit:

- completeness detection for decision-bearing phrases before model-assisted M2;
- automatic selection of an accepted baseline from Git history;
- source migration policy beyond schema version 1;
- UUIDv7 or other runtime-instance identity.

M0 handles explicit phrase declarations and caller-selected baseline directories only. It does
not claim those deferred concerns are solved.

## Unresolved architecture decisions

`open-questions.md` items not required by M0 remain open, including semantic claim versus
implication, SQLite timing, M2 Codex packaging, hook limits, workbench framework, and real-build
one-shot metrics. No M0 implementation depends on a silent answer to them.

## Deviations from source context

No scope deviation. Two M0-bounded choices were necessary and are documented:

- phrase inventory is explicit rather than inferred, because M0 forbids model dependence and
  the future detection mechanism is intentionally open;
- locked-term validation compares with a caller-supplied accepted terms directory rather than
  choosing Git history implicitly.

The initial seed folder was not a Git repository. It was initialized locally, the untouched
seed was committed as the baseline, and implementation proceeded on `feat/m0-bootstrap`. No
remote was added and nothing was pushed.

The immutable M0 boundary requires the configured Genesis SSH signer for both commit and tag;
no unsigned fallback is permitted. The `no-mistakes` PR pipeline was not initialized because it
requires an `origin` remote; all M0-local formatting, lint, test, documentation, dependency,
manifest, and live CLI gates ran directly and passed.

The earlier reproducible candidate artifact
`39c70b1d5e6c742e9fada47875d649e81a28ed97142b18eff54407ebefe4af56` is preserved as
pre-boundary lineage. It was superseded before the signed M0 boundary because its artifact did
not expose phrase-inventory incompleteness explicitly.

## Responsibility boundary

- Deterministic compiler behaviour: parsing, validation, reference resolution, hole creation,
  readiness derivation, pass ordering, canonical serialization, and hashing.
- Codex reasoning: pre-implementation term compilation, M0-scoped schema/topology choices, and
  candidate implementation.
- Human domain decisions: desired outcomes, source phrase inventory, term meaning, term locking,
  accepted Git baseline selection, and whether to advance to M1.

## Next smallest milestone

M1 begins only after this M0 evidence is accepted. Its smallest coherent increment is typed
node and edge identities plus deterministic graph serialization and graph validation, followed
by dependency traversal and affected-cone invalidation. SQLite remains deferred until file-only
querying is proven to be the bottleneck.
