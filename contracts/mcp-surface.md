# Planned MCP surface

The MCP server is not implemented in M0, but its boundary is reserved.

Candidate lifecycle tools:

```text
blueprint_initialize
blueprint_add_observation
blueprint_define_term
blueprint_lock_term
blueprint_create_goal
blueprint_compile_goal
blueprint_get_blocking_questions
blueprint_answer_question
blueprint_expand_possibility_space
blueprint_list_decisions
blueprint_propose_decision
blueprint_compile_decision
blueprint_plan_objective
blueprint_compile_action
blueprint_record_execution
blueprint_verify_execution
blueprint_status
```

Forbidden design:

```text
blueprint_edit_arbitrary_graph(json)
blueprint_write_authoritative_file(path, content)
```

Codex submits typed proposals. Deterministic compiler code controls lifecycle transitions and authoritative writes.
