use serde_json::Value;
use std::fs;
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn mcp_goal_loop_is_typed_deterministic_and_stops_before_code_generation()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    fs::create_dir_all(temp.path().join(".blueprint/terms"))?;
    fs::create_dir_all(temp.path().join(".blueprint/goals"))?;
    fs::write(
        temp.path().join(".blueprint/terms/occupancy-v1.md"),
        term_source(),
    )?;

    let requests = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"blueprint_create_goal","arguments":{"id":"blueprint.goal.loop","version":1,"title":"Trusted occupancy","outcome":"A studio owner can trust daily chair occupancy.","candidates":[{"phrase":"daily chair occupancy","blocking":true}],"proof_obligations":["Occupancy evidence is reproducible."],"evidence_requirements":["A daily occupancy record exists."],"failure_states":["Occupancy cannot be trusted."],"counterexamples":["A guessed count is accepted."],"assumptions":["The studio records check-ins."]}}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"blueprint_get_blocking_questions","arguments":{"id":"blueprint.goal.loop","version":1}}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"blueprint_answer_question","arguments":{"id":"blueprint.goal.loop","version":1,"phrase":"daily chair occupancy","term_id":"language.occupancy","term_version":1}}}"#,
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"blueprint_compile_goal","arguments":{"id":"blueprint.goal.loop","version":1}}}"#,
    ];
    let mut child = Command::new(env!("CARGO_BIN_EXE_blueprint-mcp"))
        .current_dir(temp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    {
        let stdin = child.stdin.as_mut().ok_or("MCP stdin unavailable")?;
        for request in requests {
            writeln!(stdin, "{request}")?;
        }
    }
    let output = child.wait_with_output()?;
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let responses = String::from_utf8(output.stdout)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(responses.len(), 6);
    assert_eq!(responses[0]["result"]["protocolVersion"], "2025-06-18");

    let tools = responses[1]["result"]["tools"]
        .as_array()
        .ok_or("tools/list did not return tools")?;
    let names = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        names,
        vec![
            "blueprint_create_goal",
            "blueprint_compile_goal",
            "blueprint_get_blocking_questions",
            "blueprint_answer_question",
            "blueprint_status",
        ]
    );

    let created = &responses[2]["result"]["structuredContent"]["artifact"];
    assert_eq!(
        created["goal_compilation"]["readiness"],
        "blocked_by_meaning"
    );
    assert_eq!(
        created["blocking_questions"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        created["candidate_resolutions"][0]["disposition"],
        "preserved_hole"
    );

    let questions = &responses[3]["result"]["structuredContent"]["blocking_questions"];
    assert_eq!(questions.as_array().map(Vec::len), Some(1));
    assert!(questions[0]["question"].as_str().is_some());

    let answered = &responses[4]["result"]["structuredContent"]["artifact"];
    assert_eq!(
        answered["goal_compilation"]["readiness"],
        "implementation_ready"
    );
    assert_eq!(
        answered["blocking_questions"].as_array().map(Vec::len),
        Some(0)
    );
    assert_eq!(
        answered["candidate_resolutions"][0]["disposition"],
        "accepted"
    );
    assert_eq!(answered["compiler_version"], "0.3.0");
    assert_eq!(
        responses[5]["result"]["structuredContent"]["artifact"]["artifact_hash"],
        answered["artifact_hash"]
    );
    assert!(
        temp.path()
            .join(".blueprint/compilations/blueprint.goal.loop-v1.json")
            .is_file()
    );
    assert!(
        temp.path()
            .join(".blueprint/goals/blueprint.goal.loop-v1.md")
            .is_file()
    );
    Ok(())
}

#[test]
fn malformed_goal_proposal_returns_tool_error_without_authoritative_write()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let requests = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"blueprint_create_goal","arguments":{"id":"blueprint.goal.invalid","version":1,"title":"Invalid","outcome":"An outcome exists.","candidates":[{"phrase":"","blocking":true}]}}}"#,
    ];
    let mut child = Command::new(env!("CARGO_BIN_EXE_blueprint-mcp"))
        .current_dir(temp.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    {
        let stdin = child.stdin.as_mut().ok_or("MCP stdin unavailable")?;
        for request in requests {
            writeln!(stdin, "{request}")?;
        }
    }
    let output = child.wait_with_output()?;
    assert!(output.status.success());
    let responses = String::from_utf8(output.stdout)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(responses.len(), 2);
    assert_eq!(responses[1]["result"]["isError"], true);
    assert!(
        !temp
            .path()
            .join(".blueprint/goals/blueprint.goal.invalid-v1.md")
            .exists()
    );
    Ok(())
}

fn term_source() -> &'static str {
    r#"+++
id = "language.occupancy"
version = 1
status = "locked"
scope = ["studio-operations"]
+++

# Occupancy

A recorded chair usage state.

## Exclusions

- Guessed occupancy.

## Implications

- Evidence is retained.
"#
}
