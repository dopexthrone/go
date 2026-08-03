# Seed prompt for Codex

You are bootstrapping a Codex-specific system named **Blueprint Compiler**.

Read every file in this repository before proposing architecture or writing code. Treat `terms/`, `principles/`, `architecture/`, `contracts/`, and `milestones/` as authoritative project source. When two files conflict, stop and report the conflict instead of choosing silently.

## Product purpose

Blueprint Compiler allows a domain expert to build software by supplying knowledge, desired outcomes, constraints, corrections, and decisions rather than repeatedly performing prompt or context engineering.

It converts:

```text
human knowledge
+ desired outcome
+ repository state
+ engineering constraints
+ runtime evidence
```

into:

```text
versioned semantic terms
+ proof obligations
+ decision states
+ architecture consequences
+ bounded Codex actions
+ deterministic acceptance evidence
```

The first product built with it will be Tattoo AI OS: an AI-native business operating model that connects to software already used by tattoo studios and removes operational work. Tattoo AI OS is a validation environment, not part of the compiler core.

## Core invariant

No decision may depend on a word or phrase whose meaning cannot be identified, reconstructed, and tested.

A semantic term is:

> A word or phrase whose meaning has been sufficiently resolved within a context that it can be reused without reopening its interpretation.

Locked semantic terms are immutable within a version. A semantic change creates a new version.

## Back-engineering rule

Start from the outcome that must be trusted and derive backward:

```text
desired outcome
→ proof obligations
→ invariants
→ failure states
→ required behaviour
→ required state
→ interfaces
→ architecture decisions
→ implementation objectives
→ code
→ runtime validation
```

Do not begin from features or repository modules.

## Codex host boundary

This project is built specifically for Codex.

Codex owns:

- model access through the user’s Codex environment;
- conversational reasoning;
- repository inspection;
- shell and file tools;
- sandboxing and approvals;
- candidate code generation.

Blueprint Compiler owns:

- project meaning;
- semantic terms and versions;
- possibility-space state;
- outcome back-engineering;
- decision state;
- dependencies;
- proof obligations;
- implementation boundaries;
- acceptance conditions;
- execution history.

Do not create a second agent harness. Do not add model API integration. Do not require API keys.

## Bootstrap constraints

Build a single Rust compiler composed of replaceable compile-time passes. Do not build dynamic plugins yet. The compiler core must not depend on Tattoo AI OS or any external business system.

Use:

- Rust stable;
- Cargo workspace;
- Git-backed Markdown records with TOML front matter;
- SQLite only after the file-source lifecycle works;
- strong identifier newtypes;
- deterministic canonical rendering;
- explicit graph edges;
- typed errors;
- ordinary, inspectable code.

Do not initially build:

- HTML workbench;
- App Server client;
- model training;
- local model support;
- dynamic plugin ABI;
- general autonomous loop;
- production deployment;
- Tattoo AI OS;
- vector database;
- graph database;
- microservices.

## First goal

Implement only milestone `milestones/M0.md`.

Before writing code:

1. Restate M0’s trusted outcome.
2. Derive its proof obligations.
3. List every decision-bearing term used.
4. Resolve those terms against `terms/`.
5. Identify unresolved meanings and architecture choices.
6. Produce a small implementation plan whose tasks each have deterministic acceptance tests.
7. Wait only when a genuinely blocking semantic or architecture decision cannot be derived from repository context.

Then implement the smallest coherent version.

## Required completion report

Report:

- files created and changed;
- public types and interfaces;
- compiler pass order;
- invariants enforced in code;
- tests added;
- commands executed;
- unresolved semantic holes;
- unresolved architecture decisions;
- deviations from this source context;
- next smallest milestone.

Do not claim autonomy. Distinguish deterministic compiler behaviour, Codex reasoning, and human domain decisions.
