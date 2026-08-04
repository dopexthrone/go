# Blueprint Compiler — Long-Horizon Build Goal

## 1. Desired outcome

Build a Codex-native compiler that converts human domain knowledge, desired outcomes, repository state, constraints, evidence, and corrections into:

```text
resolved semantic state
→ explicit possibility space
→ proof obligations
→ compiled decisions
→ architecture consequences
→ bounded implementation actions
→ verified Codex executions
→ updated authoritative project state
```

The system is complete when a domain expert can define a high-level outcome, answer only materially blocking questions, and allow Blueprint Compiler to derive, sequence, execute, validate, and maintain the connected software work without repeated manual context reconstruction.

The compiler must ultimately be able to use its previously trusted version to design and build a new version of itself.

## 2. Current trusted baseline

### M0 — Trusted semantic source

Status: sealed and verified.

Proven:

* semantic terms have stable typed identities and versions;
* locked versions cannot change in place;
* Markdown and TOML source is deterministic;
* unresolved meanings can become explicit semantic holes;
* canonical compilation is reproducible;
* source state produces stable artifact hashes;
* no model client is required for deterministic compilation.

### M1 — Typed graph and invalidation

Status: sealed and verified.

Proven:

* authoritative typed graph state;
* deterministic graph serialization;
* explicit node and relationship types;
* dependency traversal;
* affected-cone calculation;
* transitive invalidation;
* stale state cannot silently remain authoritative;
* M0 artifacts remain reproducible.

### M2 — Codex-native goal lifecycle

Status: sealed and verified.

Signed commit: `358a3a181ae551f9b764a11d4510e5908265f221`

Signed tag: `blueprint-m2-v0.3.0`

Representative artifact: `1220a2975aef29d3e25a332fef91d0f8ea31b60920ae54f15851e57ec63b6376`

Proven:

* local Rust MCP server over JSON-RPC stdio;
* create, compile, question, answer, and status lifecycle tools;
* accepted, rejected, and preserved-hole handling;
* complete goal-question-answer-recompile loop;
* authoritative writes restricted to validated paths;
* semantic closure remains provisional when inventory coverage is incomplete;
* M0 and M1 artifact reproduction remains intact.

M0, M1, and M2 are immutable historical baselines. Later work may supersede behaviour through new versions but must never rewrite or invalidate their signed historical evidence.

## 3. Governing invariants

1. No consequential decision may depend on an unresolved decision-bearing phrase.
2. Model confidence is not semantic evidence.
3. Uncertainty becomes an explicit hole, assumption, risk, or candidate claim.
4. Locked semantic versions are immutable.
5. A meaning change creates a new version and an invalidation cone.
6. Desired outcomes are back-engineered into proof obligations before implementation is planned.
7. Hard constraints eliminate invalid alternatives before soft criteria rank valid alternatives.
8. Generated code is always a candidate patch.
9. Deterministic validation authorizes acceptance.
10. Every implementation objective traces to an outcome, requirement, compiled decision, or validated defect.
11. Every accepted implementation records governing source versions and artifact hashes.
12. A stale decision cannot produce a new action packet.
13. Codex owns reasoning and candidate execution; Blueprint Compiler owns project meaning and acceptance state.
14. Git-backed records remain authoritative.
15. SQLite, when introduced, remains a rebuildable projection.
16. No milestone may introduce capabilities assigned to a later milestone merely because implementation appears convenient.

## 4. Execution model

The long-horizon goal is persistent, but only one milestone is active.

```text
LongHorizonGoal
├── complete target state
├── ordered milestones
├── immutable invariants
├── global non-goals
├── milestone dependency graph
└── completion definition

ActiveMilestone
├── trusted outcome
├── proof obligations
├── allowed scope
├── forbidden scope
├── blocking decisions
├── bounded objectives
├── validation gates
└── completion evidence
```

Codex must never interpret the long horizon as permission to implement every milestone continuously.

At each milestone:

```text
activate milestone
→ compile milestone goal
→ resolve blocking meaning
→ derive proof obligations
→ compile necessary decisions
→ derive bounded objectives
→ execute one objective
→ validate
→ update evidence
→ repeat
→ seal milestone
→ activate next milestone
```

A milestone advances only after its exit gate is deterministically proven and its release artifact is signed.

## 5. M3 — Outcome and proof-obligation compiler

### Trusted outcome

Given a compiled goal, Blueprint Compiler can derive a typed, reviewable account of what evidence must exist for the goal’s outcome to be trusted.

### Required capability

```text
Goal
→ Outcome
→ EvidenceRequirement
→ ProofObligation
→ Invariant
→ FailureState
→ RequiredBehaviour
```

### Required state

Implement typed records for outcome, evidence requirement, proof obligation, invariant, failure state, counterexample, required behaviour, derivation record, derivation confidence, and governing term references.

Every generated relationship must identify whether it is deterministic, supplied by a human, proposed by Codex, accepted after validation, rejected, or unresolved.

### Required compiler behaviour

The compiler must:

1. reject outcomes that remain semantically incomplete;
2. derive candidate proof obligations;
3. preserve candidate derivations separately from accepted derivations;
4. detect obligations unsupported by the source outcome;
5. detect outcomes that cannot be observed or tested;
6. generate counterexamples capable of falsifying the claimed outcome;
7. calculate which goals depend on changed obligations;
8. serialize the result deterministically.

### M3 exit proof

For the outcome `A remote studio owner can trust daily chair occupancy.`, derive and persist obligations equivalent to:

* every occupied chair has an identified renter;
* the chair and date are known;
* payment state is known;
* attendance is confirmed;
* cancelled rentals are excluded;
* disputed evidence remains visible;
* duplicate source events cannot duplicate occupancy.

The output must distinguish compiler facts, Codex proposals, human decisions, and unresolved claims.

### Forbidden during M3

Decision ranking, repository indexing, action packets, Codex code execution, SQLite, autonomous continuation, and Tattoo AI OS implementation.

## 6. M4 — Decision compiler

Blueprint Compiler can select an implementable alternative only after defining what makes the decision valid and preferable. The lifecycle is:

```text
Discovered → Framing → BlockedByMeaning → ExploringAlternatives → Evaluating → Compiled → Implemented → Validating → Validated
```

Side states are `Invalidated`, `Superseded`, and `Rejected`.

Each decision contains its question, scope, governing term versions, hard constraints, soft criteria, measurement rules, thresholds, alternatives, evidence, assumptions, risks, consequences, reversibility, proof obligations, validation tests, selected alternative, and rationale. Kernel tests precede final selection. Invalid alternatives are rejected before valid alternatives are compared.

M4 must compile a rule such as `payment received AND (check-in recorded OR manager confirmation recorded)` and derive consequences for occupancy, reconciliation, visibility, disputes, cancellation, sources, and tests.

Forbidden: arbitrary confidence scores, first-feasible selection, biased tests, repository mutation, and action execution.

## 7. M5 — Repository and architecture compiler

Connect project meaning and compiled decisions to an actual Rust repository without treating model inference as authoritative fact. Record workspace members, dependencies, modules, symbols, imports, features, binaries, configuration, migrations, schemas, tests, ownership, commits, and diffs.

Architecture nodes include component, module, interface, data owner, persistence boundary, external system, process, event, deployment unit, trust boundary, and test boundary. Relationships include `OWNS`, `DEPENDS_ON`, `CALLS`, `IMPLEMENTS`, `REALIZES`, `PERSISTS`, `EMITS`, `CONSUMES`, `EXPOSES`, `TESTED_BY`, and `CONSTRAINED_BY`. Observed facts are distinct from Codex proposals.

SQLite is gated until file-backed graph querying is measurably insufficient, all state is Git-rebuildable, no semantic information exists only in SQLite, and rebuild tests exist.

## 8. M6 — Objective and action-packet compiler

Convert compiled state into the smallest complete Codex implementation action. Build objectives contain source outcome, proof obligations, decisions, architecture change, dependency closure, expected delta, completion evidence, reversibility, priority, risk, and status.

Action packets contain immutable identity, governing terms, requirements, decisions, affected nodes, allowed and forbidden paths, interfaces, invariants, non-goals, commands, tests, known holes, budget, and source artifact hash. No Codex implementation is executed during M6.

## 9. M7 — Verified Codex execution

Execute immutable action packets in isolated Git worktrees with bounded paths, captured commands, recorded configuration, and deterministic validation. Lifecycle: `Prepared → Running → CandidateProduced → Validating → Accepted`, with explicit rejection, repair, domain-input, architecture, and security states.

Validators cover semantic integrity, stale dependencies, architecture, path bounds, hashes, formatting, compilation, linting, tests, obligations, and execution records. Multiple bounded actions are required; failures are classified rather than blindly retried.

## 10. M8 — Persistent build loop

Load authoritative state, verify the active horizon and milestone, select a ready objective, compile an immutable packet, execute Codex, validate, accept or reject, update evidence, and continue or stop. Stop on semantic holes, conflicts, unauthorized irreversible decisions, security changes, repeated validation failure, budget exhaustion, completion, inconsistency, or scope overflow. Validation failures compile bounded repairs after defect classification.

## 11. M9 — Safe self-hosting

A trusted compiler version compiles and validates a change to itself. Preserve frozen source, goal, graph, decision, and packet corpora; differential compilation; semantic, graph, invalidation, and validator diffs; full regression; signatures; and rollback. Protected subsystems require explicit human approval. The old compiler validates the new compiler before release.

## 12. M10 — Operational workbench

Provide projections for horizon, milestone, terms, holes, possibility space, obligations, decisions, cones, architecture, objectives, packets, executions, validation, stale state, and runtime evidence. The workbench proposes typed mutations but is never a second source of truth. Codex App Server integration belongs here.

## 13. M11 — Tattoo AI OS vertical validation

Build one complete operational workflow: connect Gmail and Google Calendar, construct studio work state, detect neglected work, display a typed work item, prepare one bounded action, request approval, execute, and verify the business outcome. Derive authority, identity, events, workflow, permissions, approval, audit, recovery, and validation.

## 14. M12 — Multi-studio validation and product hardening

Validate across Rocky Mountain Tattoo and Princelet Tattoo, London. Distinguish shared capability, studio configuration or overlay, and explicit exceptions. Measure compiler quality and Tattoo AI OS value, then compile the final product-position decision from evidence.

## 15. Global forbidden scope

Until explicitly activated, do not build generic support for other harnesses, direct model clients, model training, vector retrieval as truth, graph databases, dynamic plugins, distributed swarms, autonomous deployment, Kubernetes or microservices, native mobile applications, broad Tattoo AI OS functionality, or commercial marketplace packaging.

## 16. Long-horizon completion definitions

* **Compiler execution complete:** M3–M7 sealed.
* **Original compiler thesis operational:** M3–M8 sealed.
* **Bootstrap complete:** M3–M9 sealed.
* **Product thesis validated:** M3–M12 sealed.

## 17. Current active milestone

Activate **M10 — Operational workbench**. M0–M9 are sealed; M11–M12 remain
visible but inactive. The signed M10 releases currently establish deterministic
projection, typed mutation validation, authority-gated application, loop
selection, operational state projection, and retained operation-result
projection. M10 remains active until its complete exit gate is explicitly
compiled and signed.

Before implementing or advancing M10:

1. compile the current M10 objective as a Blueprint goal;
2. identify every decision-bearing phrase;
3. derive M9 proof obligations;
4. identify unresolved semantic terms;
5. list architecture decisions M3 genuinely requires;
6. produce bounded build objectives;
7. execute only the first accepted objective;
8. preserve M0–M9 reproduction;
9. stop if M10 requires changing a sealed invariant.

The first M9 implementation action is the smallest frozen-corpus and differential-compilation contract without self-promotion or protected-subsystem changes.

## Native `/goal` and Blueprint `$goal`

Do not replace native `/goal`:

```text
/goal       native Codex long-running session objective
$goal       current Blueprint compiler skill
```

The native goal persists with the active chat. The compiled Blueprint goal persists in Git and survives new sessions, forks, compaction, and model changes. There is no documented `GoalChanged` hook; hook transcript files are not a synchronization interface.

Use:

```text
/goal Build Blueprint Compiler from the sealed M2 baseline through verified self-hosting and real product validation. Follow docs/LONG-HORIZON-GOAL.md. Execute only the current milestone, preserve signed baselines, compile decisions before implementation, and stop for blocking semantic, architecture, security, or validation failures.

$goal Compile docs/LONG-HORIZON-GOAL.md as the authoritative long-horizon goal. Preserve the complete horizon, but activate and execute M3 only.
```

The MCP server is project-scoped through `.codex/config.toml`; its initialization instructions must direct Codex to consult the authoritative goal before consequential work.

[1]: https://developers.openai.com/codex/developer-commands "Developer commands | ChatGPT Learn"
[2]: https://developers.openai.com/codex/build-skills "Build skills | ChatGPT Learn"
[3]: https://developers.openai.com/codex/hooks "Hooks | ChatGPT Learn"
[4]: https://developers.openai.com/codex/mcp "Model Context Protocol | ChatGPT Learn"
