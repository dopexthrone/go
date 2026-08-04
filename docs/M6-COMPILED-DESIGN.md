# M6 compiled design

Status: active milestone; semantic gate closed. No Codex execution occurs in
M6.

Source goal: `.blueprint/goals/blueprint.goal.m6-objective-action-packet-v1.md`

Compilation artifact: `527193567a0bd8ea748f668456d4a8557e1efeddf0c3dbb2f8935e8fc02b6f6f`

## Governing terms

`build objective`, `action packet`, `dependency closure`, `completion evidence`,
`expected repository delta`, `execution budget`, and `reversibility` are locked
M6 terms at version 1. The compiler reports zero detected holes, incomplete
inventory coverage, and a provisional closure claim.

## Architecture decision

M6 adds typed, file-authoritative domain records and deterministic canonical
serialization. It does not add action execution, worktrees, repository
mutation, SQLite, networking, or model clients. Codex-specific execution stays
outside the compiler core.

## First bounded objective

Implement `BuildObjective` and `ActionPacket` contracts with explicit source
references, allowed/forbidden paths, invariants, tests, non-goals, execution
budget, reversibility, and source artifact hash. Candidate packets remain
unexecutable until M7.
