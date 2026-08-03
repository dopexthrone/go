# M0 compiled design

- Status: implementation authority for M0 only
- Version: 1
- Compiled: 2026-08-03
- Source: `PROMPT.md`, `milestones/M0.md`, and every manifest-listed seed file

## Trusted outcome

A Git repository can store versioned semantic terms and desired outcomes, compile them
without a model call, preserve explicitly declared unresolved decision-bearing phrases as
semantic holes, block readiness when any such hole is blocking, and reproduce the same
canonical artifact bytes and SHA-256 hash from the same semantic source and compiler version.

## Proof obligations

| ID | Obligation | Deterministic evidence |
| --- | --- | --- |
| M0-P01 | Semantic terms have stable typed identifiers and positive versions. | Newtype construction tests reject invalid IDs and version zero. |
| M0-P02 | Required term definition fields are enforced. | Parser tests reject a missing title, definition, scope, exclusions, or implications. |
| M0-P03 | Locked term versions cannot change in place. | Baseline comparison rejects removal, unlocking, or canonical content changes at the same ID and version. |
| M0-P04 | Human-readable source parses deterministically. | Repeated parse tests produce equal typed records. |
| M0-P05 | Canonical rendering is stable. | Parse-render-parse and repeated-render tests produce identical bytes. |
| M0-P06 | A goal references exact governing term versions. | Goal parser and resolver tests use typed ID/version references and reject missing registry entries. |
| M0-P07 | An explicitly declared unresolved decision-bearing phrase becomes a semantic hole. | Goal compilation test observes a typed hole with the source phrase and affected goal. |
| M0-P08 | A blocking hole prevents implementation readiness. | Readiness test returns `BlockedByMeaning`; non-blocking holes remain in the result. |
| M0-P09 | Equal semantic source and compiler version produce an equal artifact hash. | Independent compile runs assert byte-for-byte artifact and hash equality. |
| M0-P10 | Deterministic compilation requires no model. | Dependency audit and tests show no model or network client in the compiler path. |
| M0-P11 | Compiler passes run in declared order and IDs are unique. | Pipeline tests observe order and reject duplicate pass IDs. |

## Decision-bearing term resolution

### Locked seed terms used directly

| Phrase | Registered term | Use in M0 |
| --- | --- | --- |
| semantic term | `language.semantic-term@1` | Source record whose meaning and scope can be reused. |
| decision-bearing phrase | `language.decision-bearing-phrase@1` | Explicit goal input whose interpretation can change compilation readiness. |
| semantic hole | `language.semantic-hole@1` | Preserved unresolved phrase with blocking state and affected goal. |

The other locked seed terms are valid project vocabulary but do not control an M0
implementation decision.

### M0-local resolved terms

These definitions govern implementation and are seeded as versioned records under
`.blueprint/terms/` before compiler code is accepted.

| Phrase | Versioned meaning for M0 |
| --- | --- |
| stable typed identifier | A validated dot-separated lowercase identifier stored behind a Rust newtype; invalid raw strings cannot enter domain state. |
| term version | A positive `u32` that forms identity together with a term ID. |
| required definition fields | Term ID, version, status, non-empty scope, title, definition, exclusions, and implications. |
| locked term version | A term whose canonical record must still exist, remain locked, and remain byte-equivalent after canonicalization when compared with an accepted baseline registry. |
| meaning change | A canonical change to title, definition, scope, exclusions, implications, examples, or counterexamples. It requires a new version. |
| governing term reference | An exact semantic term ID and version listed by a goal. |
| desired outcome | An observable state that must become trustworthy and from which proof obligations are derived backward. |
| canonical rendering | UTF-8, LF-only output with fixed field and section order, canonical collection ordering, trimmed structural whitespace, and one trailing newline. |
| deterministic compilation | Equal typed source state plus equal compiler version produces equal canonical artifact bytes and hash. |
| implementation-ready goal | A compiled goal whose governing references resolve and which contains no blocking semantic hole. |
| artifact hash | Lowercase SHA-256 of the canonical artifact payload excluding the hash field itself and including the compiler version. |
| source state | Parsed terms and goals sorted by typed identity and represented canonically; filesystem traversal order and timestamps are excluded. |
| semantic closure | Goal-relative evidence containing detected-hole count, phrase-inventory status, and permitted closure-claim strength. |
| semantic inventory status | `incomplete` means the compiler has not proven its explicit phrase inventory covers every decision-bearing phrase. |
| semantic closure claim | `provisional` means no unresolved meaning was found only within phrases the compiler knew to inspect. |

## Semantic holes

### Non-blocking residue

- Automatic or model-assisted detection of undeclared decision-bearing phrases remains open
  under `open-questions.md` item 5. M0 compiles only decision-bearing phrases explicitly
  declared in goal front matter and does not claim that declaration is complete.
- A fully automated accepted-baseline lookup from Git history is deferred. M0 exposes
  deterministic comparison against an explicitly supplied baseline term directory; Git
  selects and versions that baseline.
- Source migration policy remains unresolved because M0 defines only schema version 1.
- UUIDv7 identity remains unresolved because hierarchical IDs satisfy M0 and preserve the
  option to add execution-instance IDs later.

None of these holes changes the M0 proof obligations above.

### Semantic closure boundary

Implementation readiness and semantic closure are separate artifact fields. M0 may derive
`implementation_ready` when no declared blocking phrase remains unresolved, but it cannot claim
complete semantic closure while automatic phrase-inventory completeness is unproven.

```rust
SemanticClosure {
    detected_holes: 0,
    inventory_status: Incomplete,
    closure_claim: Provisional,
}
```

`detected_holes: 0` therefore means only that no holes were found within inspected phrases.

## Architecture decisions required by M0

### Source schema

Term source uses Markdown with TOML front matter:

```text
+++
id = "language.semantic-term"
version = 1
status = "locked"
scope = ["blueprint-compiler"]
+++

# Semantic term

Definition paragraph.

## Exclusions

- ...

## Implications

- ...
```

`Examples` and `Counterexamples` are optional known sections. Unknown level-two sections are
rejected instead of being discarded. Collections are set-like and canonically sorted.

Goal source uses the same envelope. Its front matter contains `id`, `version`, `status`,
`governing_terms`, and `decision_phrases`. A decision phrase has `phrase`, `blocking`, and an
optional exact `term_id` plus `term_version`. Omitting the exact reference creates a hole.
Supplying only one half of the reference is invalid source.

This settles `open-questions.md` item 1 only for M0 schema version 1.

### Identifiers

Term and goal IDs use lowercase dot-separated segments. Each segment begins with an ASCII
letter or digit and may continue with ASCII letters, digits, or hyphens. Versions are positive
integers. Rust newtypes prevent raw IDs and versions from crossing domain boundaries.

This settles the M0 portion of `open-questions.md` item 2 without deciding future runtime IDs.

### Locked-version validation

Validation accepts a current registry and an explicit accepted baseline registry. For every
baseline term whose status is locked:

1. the same ID/version must still exist;
2. it must still be locked;
3. its canonical semantic record must be equal.

A changed meaning is valid only at a new version. The compiler does not update or choose the
accepted Git baseline.

### Canonical artifact and hash

The canonical compilation artifact is compact JSON emitted from typed structs with fixed field
order and all records pre-sorted by identity. It contains:

- schema version;
- compiler version;
- ordered pass IDs;
- ordered canonical source terms;
- ordered goal compilations;
- preserved holes;
- readiness state.

SHA-256 input is the exact canonical JSON payload before the `artifact_hash` field is attached.
No timestamp, absolute path, Git worktree path, filesystem enumeration order, or random value
enters the payload.

This settles `open-questions.md` item 3 for M0.

### Explicit phrase inventory

M0 does not infer semantics from arbitrary prose. A human or Codex reasoning step proposes the
decision-bearing phrase inventory in goal source. Deterministic compiler code either resolves
each exact declared reference or preserves a hole. This keeps Codex reasoning, deterministic
compiler behaviour, and human decisions distinct.

## System topology

```text
.blueprint Markdown/TOML source
        |
        v
blueprint-source
  parse + canonical render + sorted load
        |
        v
blueprint-validation
  schema + duplicates + baseline immutability
        |
        v
blueprint-engine
  validate-registry
  -> resolve-governing-terms
  -> compile-goals
        |
        v
canonical CompilationArtifact + SHA-256
        |
        v
blueprint-cli
  init | term validate | goal add | goal compile | compile
```

Dependency direction:

```text
blueprint-domain
  <- blueprint-source
  <- blueprint-validation
  <- blueprint-engine
  <- blueprint-cli
```

`blueprint-engine` may depend on source and validation; source and validation share domain
types but do not depend on the CLI. Codex-specific integration, model access, databases,
business-domain code, and dynamic loading are absent.

## Public interfaces planned

- Domain newtypes: `TermId`, `GoalId`, `TermVersion`, `PassId`.
- Domain records: `SemanticTerm`, `TermRef`, `GoalSource`, `DecisionPhrase`, `SemanticHole`,
  `SemanticClosure`, `SemanticInventoryStatus`, `SemanticClosureClaim`, `GoalCompilation`,
  `GoalReadiness`.
- Source operations: parse/render a term or goal; load a sorted project source tree.
- Validation operations: validate a registry; compare locked terms with a baseline.
- Engine boundary: replaceable `CompilerPass` trait, validated `CompilerPipeline`, and
  deterministic `compile_project`.
- CLI commands: `init`, `term validate`, `goal add`, `goal compile`, and `compile`.

## Compiler pass order

1. `validate-registry`
2. `resolve-governing-terms`
3. `compile-goals`

The pipeline constructor rejects duplicate IDs. Rendering and hashing consume the completed
typed state; they are output formation, not semantic passes.

## Implementation plan and acceptance tests

1. **Workspace and ontology.** Create the five required crates, stable toolchain declaration,
   M0-local term records, and one M0 goal record. Accept with `cargo metadata --no-deps` and
   source parser tests over the seeded records.
2. **Source and validation lifecycle.** Implement typed Markdown/TOML parsing, canonical
   rendering, duplicate checks, and baseline lock comparison. Accept with every source and
   immutability test named in `milestones/M0.md`.
3. **Goal compiler and pass pipeline.** Implement explicit phrase resolution, hole preservation,
   readiness, ordered passes, duplicate-pass rejection, canonical artifact creation, and hashing.
   Accept with hole, readiness, pass-order, and independent determinism tests.
4. **CLI and repository proof.** Implement the five initial commands without model/network
   integration. Accept with CLI integration tests plus two real repository compiles whose
   artifact bytes and hashes are equal.
5. **Final gate.** Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
   --all-features -- -D warnings`, `cargo test --workspace --all-features`, CLI smoke commands,
   and a requirement-by-requirement M0 audit.

## Provenance

- Cargo workspace behaviour: <https://doc.rust-lang.org/cargo/reference/workspaces.html>
- Cargo dependency lock behaviour: <https://doc.rust-lang.org/cargo/reference/resolver.html>
- Serde typed serialization: <https://serde.rs/derive.html>
- TOML specification: <https://toml.io/en/v1.0.0>
- Rust `toml` crate typed deserialization: <https://docs.rs/toml/latest/toml/>
- RustCrypto SHA-256 implementation: <https://docs.rs/sha2/latest/sha2/>

## Explicit non-goals

SQLite, graph traversal, MCP, Codex skills, hooks, action packets, code generation, Tattoo AI
OS, autonomous execution, dynamic plugins, model clients, HTML UI, and deployment.
