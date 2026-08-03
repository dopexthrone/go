# M2 completion report

- Status: complete
- Version: `0.3.0`
- Verified: 2026-08-03
- Branch: `feat/m2-codex-goal`
- Parent boundary: signed tag `blueprint-m1-v0.2.0`

## Trusted outcome evidence

The current M2 goal compiles through the local MCP server to:

```json
{
  "schema_version": 1,
  "compiler_version": "0.3.0",
  "readiness": "implementation_ready",
  "detected_holes": 0,
  "blocking_questions": 0,
  "artifact_hash": "1220a2975aef29d3e25a332fef91d0f8ea31b60920ae54f15851e57ec63b6376"
}
```

The artifact remains bounded: zero detected holes does not upgrade incomplete phrase inventory
to complete semantic closure.

## MCP boundary

The local `blueprint-mcp` process implements newline-delimited JSON-RPC MCP lifecycle messages:

```text
initialize → notifications/initialized → tools/list → tools/call → EOF
```

`tools/list` exposes exactly five typed lifecycle tools:

```text
blueprint_create_goal
blueprint_compile_goal
blueprint_get_blocking_questions
blueprint_answer_question
blueprint_status
```

No arbitrary graph mutation, arbitrary path write, model client, code-generation, or execution
tool is exposed. Tool failures are structured MCP results with `isError: true`.

## Full conversational proof

The real subprocess integration test executes this sequence:

```text
Codex submits a desired outcome and one unresolved candidate phrase
        ↓
compiler writes typed goal + derived compilation artifact
        ↓
compiler returns one deterministic blocking question
        ↓
Codex submits an exact registered TermRef answer
        ↓
compiler rewrites the typed goal and emits a new artifact
        ↓
readiness becomes implementation_ready; blocking question set is empty
        ↓
compile_goal reproduces the final artifact hash
        ↓
the loop stops before code generation
```

The malformed-proposal integration test proves an empty candidate is returned as a structured
tool error and no goal file is written. The engine tests prove accepted, rejected, and preserved
candidate dispositions independently of the MCP transport.

## Authoritative write boundary

The server can write only:

```text
.blueprint/goals/<validated-goal-id>-v<version>.md
.blueprint/compilations/<validated-goal-id>-v<version>.json
```

Those destinations are constructed from validated `GoalId` values. Candidate semantic meanings
never enter the locked term registry. Invalid answers are rejected before source or compilation
bytes change.

## Proof audit

| Obligation | Evidence | Result |
| --- | --- | --- |
| Typed goal proposal | Domain `GoalProposal` and closed MCP input schemas. | Proven |
| Candidate acceptance | Exact registered `TermRef` becomes `accepted`. | Proven |
| Candidate rejection | Unknown exact `TermRef` becomes `rejected_candidate` and remains a hole. | Proven |
| Hole preservation | Missing candidate meaning becomes `preserved_hole` and a blocking question. | Proven |
| Deterministic questions | Questions are derived from blocking holes, sorted, and expose exact candidate terms. | Proven |
| Typed answer | Unknown answers fail without mutation; registered answers update one phrase. | Proven |
| Derived records | Proof obligations, evidence requirements, failure states, counterexamples, and assumptions are preserved in the artifact. | Proven |
| Versioned artifact | Canonical JSON and SHA-256 exclude only the hash field. | Proven |
| MCP lifecycle | Actual subprocess test covers initialize, initialized notification, tool discovery, and tool calls. | Proven |
| No direct mutation | Skill forbids direct writes; server exposes no arbitrary path or graph tool. | Proven |
| M0/M1 compatibility | Existing M1 proof reproduces signed M0 and signed M1 artifacts after package version bump. | Proven |
| No code generation | Skill and tool list stop at goal compilation; no generation or execution dependency exists. | Proven |

## Preserved residue

M2 does not prove that Codex's proposed phrase inventory or proof candidates are semantically
complete. The deterministic compiler only adjudicates exact registered references and preserves
the rest as explicit residue. Outcome back-engineering, decision alternatives, implementation
objectives, code generation, and execution remain M3+ work.

The MCP server is local and stdio-only. Authentication, remote transport, persistence beyond
Git-backed files, and autonomous loops remain outside M2.
