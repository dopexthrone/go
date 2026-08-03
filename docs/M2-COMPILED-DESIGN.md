# M2 compiled design: Codex-native `/goal`

Status: pre-implementation contract

Compiler target: `0.3.0`

Parent boundary: signed tag `blueprint-m1-v0.2.0`

## Trusted outcome

Codex can submit a typed desired-outcome proposal to a local Rust MCP server, receive a
deterministic goal compilation, ask only the returned blocking questions, submit typed answers,
and receive a revised versioned artifact. The compiler, not Codex, decides whether a candidate is
accepted, rejected, or preserved as a semantic hole.

M2 does not generate code, mutate arbitrary graph JSON, invoke a model from Rust, or permit a
Codex explanation to override deterministic validation.

## Authorized surfaces

```text
Codex `/goal` skill
        ↓ typed JSON-RPC over stdio
local blueprint-mcp server
        ↓ typed lifecycle calls
blueprint source + deterministic engine
        ↓
versioned `.blueprint/compilations/*.json`
```

The server exposes only lifecycle tools:

```text
blueprint_create_goal
blueprint_compile_goal
blueprint_get_blocking_questions
blueprint_answer_question
blueprint_status
```

There is no arbitrary path writer, arbitrary graph mutation tool, code-generation tool, or model
client.

## Registered meanings

| Decision-bearing phrase | Governing term |
| --- | --- |
| Codex goal skill | `blueprint.codex-goal-skill@1` |
| goal proposal | `blueprint.goal-proposal@1` |
| candidate semantic meaning | `blueprint.candidate-semantic-meaning@1` |
| blocking question | `blueprint.blocking-question@1` |
| typed lifecycle tool | `blueprint.typed-lifecycle-tool@1` |
| authoritative goal write | `blueprint.authoritative-goal-write@1` |
| goal compilation artifact | `blueprint.goal-compilation-artifact@1` |
| MCP lifecycle server | `blueprint.mcp-lifecycle-server@1` |
| full conversational goal loop | `blueprint.goal-interaction-loop@1` |

The semantic inventory remains explicit but incomplete. M2 therefore preserves the M1
`detected_holes`, `inventory_status`, and `closure_claim` distinction.

## Typed proposal and lifecycle

```text
GoalProposal
├── goal identity, title, outcome
├── candidate semantic meanings[]
├── candidate proof obligations[]
├── candidate evidence requirements[]
├── candidate failure states[]
├── candidate counterexamples[]
└── assumptions[]

GoalInteractionArtifact
├── source goal
├── M0 GoalCompilation
├── candidate dispositions[]
├── derived proof/evidence/failure/counterexample records
├── assumptions
├── affected node references
├── blocking questions[]
└── artifact hash
```

Candidate disposition is deterministic:

```text
exact registered TermRef      → accepted
well-formed phrase with none  → preserved_hole
well-formed unknown TermRef   → rejected_candidate + preserved_hole
malformed/empty proposal      → typed tool error; no authoritative write
```

Answers accept only an exact registered term reference. An unknown reference is rejected without
changing the goal source. A valid answer replaces one unresolved phrase, rewrites the canonical
goal record, and writes a new compilation artifact.

## Authoritative writes

`blueprint_create_goal` writes one canonical `.blueprint/goals/<id>-v<version>.md` record and one
canonical `.blueprint/compilations/<id>-v<version>.json` artifact. `blueprint_answer_question`
rewrites only the selected typed goal record and its derived artifact. Both paths are constructed
from validated `GoalId` values; no caller-supplied path is accepted.

Compilation artifacts are derived and rebuildable. Existing M0 and M1 artifacts remain byte
compatible because their domain schemas and compiler paths are not changed.

## MCP protocol boundary

The server implements JSON-RPC 2.0 over newline-delimited stdio with the MCP lifecycle:

```text
initialize → notifications/initialized → tools/list/tools/call → EOF
```

It negotiates supported protocol versions `2025-11-25`, `2025-06-18`, and `2025-03-26`, echoes
the selected version, declares the `tools` capability, returns tool failures inside MCP tool
results with `isError: true`, and never writes protocol diagnostics to stdout.

## Codex skill contract

The repository-local `.codex/skills/goal/SKILL.md` is the sole `/goal` skill. It instructs Codex
to:

1. call `blueprint_create_goal` with a typed proposal;
2. inspect `blueprint_get_blocking_questions`;
3. ask only those questions in the human conversation;
4. submit exact answers with `blueprint_answer_question`;
5. stop and report the versioned artifact while blocking questions remain;
6. never write `.blueprint` files directly and never generate implementation code.

The local `.codex/config.toml` registers the MCP command using `cargo run -p blueprint-mcp`.

## Proof obligations

1. MCP `initialize`, `initialized`, `tools/list`, and `tools/call` obey the negotiated JSON-RPC
   lifecycle.
2. Tool schemas expose only the five typed lifecycle tools.
3. Valid exact candidates are accepted; unknown candidates are rejected and preserved as holes;
   unresolved candidates remain holes.
4. Empty or malformed proposals return typed errors and do not write authoritative files.
5. Blocking questions are deterministic, sorted, and correspond one-to-one with blocking holes.
6. A valid answer updates one phrase, reduces the blocking question set, and writes a new
   canonical artifact.
7. An invalid answer leaves both source and artifact bytes unchanged.
8. A full create → questions → answer → compile loop passes through the actual MCP stdio server.
9. No code-generation or arbitrary-write tool is exposed.
10. M0 and M1 deterministic artifacts remain reproducible from their signed boundaries.

## Exit boundary

M2 proves Codex can drive a typed, deterministic goal-resolution conversation through a local
MCP boundary. It does not prove semantic discovery quality, outcome back-engineering depth,
decision compilation, code generation, or autonomous execution.
