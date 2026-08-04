---
name: goal
description: Run the Blueprint Compiler typed goal-resolution loop through its local MCP lifecycle tools when the user invokes /goal or asks to compile a desired outcome.
---

# Blueprint `$goal` workflow

This skill is distinct from Codex's native `/goal` command.

* Native `/goal` is the session-level Codex north star. It is managed by Codex
  (`/goal`, `edit`, `pause`, `resume`, `clear`) and is not compiler state.
* `$goal` invokes this interaction workflow and sends goal state through the
  project-scoped Blueprint MCP server.
* `.blueprint/goals/*` and their compilation artifacts are the authoritative,
  versioned, Git-backed compiler state.

Never scrape hook transcripts or assume a `GoalChanged` hook exists to
synchronize these layers. For a long horizon, point native `/goal` at the
document and compile that document with `$goal`; preserve the complete horizon
but activate only the requested milestone.

Use the configured `blueprint` MCP server. The compiler owns authoritative state and deterministic
validation; your role is to propose candidate meanings and ask the human only the questions the
compiler returns.

## Protocol

1. Capture the user's desired outcome without generating implementation code.
2. Call `blueprint_create_goal` with a stable dot-separated `id`, `version: 1`, concise `title`,
   the exact `outcome`, and typed `candidates`.
3. Propose only phrases that can change the goal. For a known meaning, provide the exact
   `term_id` and positive `term_version`. For an unresolved phrase, omit both. Include proposed
   proof obligations, evidence requirements, failure states, counterexamples, and assumptions
   when the conversation supports them.
4. Inspect `artifact.blocking_questions` or call `blueprint_get_blocking_questions`.
5. Ask only those returned questions. Do not invent additional questions or infer an answer.
6. Submit an exact answer with `blueprint_answer_question`; never write `.blueprint` files
   directly and never call an arbitrary path or graph mutation tool.
7. Repeat until no blocking question remains, then call `blueprint_compile_goal` and report the
   artifact hash, readiness, semantic holes, closure status, candidate dispositions, and derived
   records.
8. Stop before implementation. M2 does not authorize code generation, action packets, or
   execution.

## Truth boundary

`accepted` means the exact term reference already exists in the locked registry. A
`rejected_candidate` remains unresolved; it is not a new term. `preserved_hole` is explicit
residue. Never describe `detected_holes: 0` as complete semantic closure when
`inventory_status` is `incomplete` or `closure_claim` is `provisional`.

If a tool returns `isError: true`, report the deterministic error and leave authoritative source
unchanged. Do not route around a validation failure.
