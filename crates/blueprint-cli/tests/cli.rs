use std::fs;
use std::process::Command;

use blueprint_domain::{
    BuildLoopState, BuildObjective, NodeId, NodeRef, ObjectiveStatus, Reversibility, TermVersion,
};
use blueprint_engine::{build_frozen_corpus_manifest, build_loop_state_hash};
use blueprint_source::{
    canonical_build_loop_state_bytes, canonical_frozen_corpus_manifest_bytes,
    read_build_loop_state, read_differential_report, read_trusted_validator_artifact,
    read_workbench_application_evidence, read_workbench_projection, write_build_loop_state,
    write_frozen_corpus_manifest,
};

#[test]
fn init_and_goal_add_create_human_readable_source() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let init = blueprint(temp.path(), &["init"])?;
    assert!(
        init.status.success(),
        "{}",
        String::from_utf8_lossy(&init.stderr)
    );

    let add = blueprint(
        temp.path(),
        &[
            "goal",
            "add",
            "--id",
            "blueprint.goal.demo",
            "--title",
            "Demo",
            "--outcome",
            "A deterministic goal exists.",
            "--phrase",
            "trusted result",
        ],
    )?;
    assert!(
        add.status.success(),
        "{}",
        String::from_utf8_lossy(&add.stderr)
    );
    let goal = fs::read_to_string(
        temp.path()
            .join(".blueprint/goals/blueprint.goal.demo-v1.md"),
    )?;
    assert!(goal.contains("# Demo"));
    assert!(goal.contains("phrase = \"trusted result\""));
    Ok(())
}

#[test]
fn repository_compile_is_byte_for_byte_deterministic() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    fs::create_dir_all(temp.path().join(".blueprint/terms"))?;
    fs::create_dir_all(temp.path().join(".blueprint/goals"))?;
    fs::write(
        temp.path().join(".blueprint/terms/semantic-term-v1.md"),
        term_source(),
    )?;
    fs::write(
        temp.path().join(".blueprint/goals/demo-v1.md"),
        goal_source(),
    )?;

    let first = blueprint(temp.path(), &["compile"])?;
    let second = blueprint(temp.path(), &["compile"])?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(
        second.status.success(),
        "{}",
        String::from_utf8_lossy(&second.stderr)
    );
    assert_eq!(first.stdout, second.stdout);
    let output = String::from_utf8(first.stdout)?;
    assert!(output.contains("\"compiler_version\":\"0.1.0\""));
    assert!(output.contains("\"artifact_hash\""));
    assert!(output.contains("\"implementation_ready\""));
    assert!(output.contains(
        "\"semantic_closure\":{\"detected_holes\":0,\"inventory_status\":\"incomplete\",\"closure_claim\":\"provisional\"}"
    ));
    Ok(())
}

#[test]
fn workbench_snapshot_is_deterministic_and_persists_authoritative_state()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let init = blueprint(temp.path(), &["init"])?;
    assert!(init.status.success());
    fs::write(
        temp.path().join(".blueprint/terms/semantic-term-v1.md"),
        term_source(),
    )?;
    fs::write(
        temp.path().join(".blueprint/goals/demo-v1.md"),
        goal_source(),
    )?;
    let first = blueprint(temp.path(), &["workbench", "snapshot"])?;
    let second = blueprint(temp.path(), &["workbench", "snapshot"])?;
    assert!(first.status.success());
    assert!(second.status.success());
    let projection = read_workbench_projection(temp.path())?;
    assert_eq!(projection.active_milestone, "m10-operational-workbench");
    assert_eq!(first.stdout, second.stdout);
    assert!(!projection.artifact_hash.is_empty());
    assert_eq!(projection.goal_compilations.len(), 1);
    assert_eq!(projection.goal_compilations[0].semantic_holes.len(), 0);
    Ok(())
}

#[test]
fn workbench_apply_updates_only_after_hash_and_lifecycle_gate()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let init = blueprint(temp.path(), &["init"])?;
    assert!(init.status.success());
    let node = |id: &str| {
        Ok::<_, Box<dyn std::error::Error>>(NodeRef {
            id: NodeId::new(id)?,
            version: TermVersion::new(1)?,
        })
    };
    let objective = BuildObjective {
        objective: node("blueprint.objective.cli-apply")?,
        source_outcome: node("blueprint.outcome.cli-apply")?,
        proof_obligations: vec![node("blueprint.obligation.cli-apply")?],
        decisions: Vec::new(),
        architecture_change: Vec::new(),
        dependency_closure: vec![node("blueprint.obligation.cli-apply")?],
        expected_repository_delta: vec![".blueprint/loop/state-v1.json".to_owned()],
        completion_evidence: vec!["application evidence".to_owned()],
        reversibility: Reversibility::Reversible,
        priority: "bounded".to_owned(),
        risk: "low".to_owned(),
        status: ObjectiveStatus::Ready,
    };
    let state = BuildLoopState {
        horizon: node("blueprint.horizon.cli")?,
        active_milestone: "m10-operation-contract".to_owned(),
        objectives: vec![objective.clone()],
        executions: Vec::new(),
        stop_reason: None,
    };
    let state_bytes = canonical_build_loop_state_bytes(&state)?;
    write_build_loop_state(temp.path(), &state_bytes)?;
    let hash = build_loop_state_hash(&state)?;
    let applied = blueprint(
        temp.path(),
        &[
            "workbench",
            "apply",
            "--operation",
            "blueprint.operation.cli-apply@1",
            "--target",
            "blueprint.objective.cli-apply@1",
            "--expected-state-hash",
            &hash,
            "--objective-status",
            "packetized",
            "--rationale",
            "packetize bounded objective",
        ],
    )?;
    assert!(
        applied.status.success(),
        "{}",
        String::from_utf8_lossy(&applied.stderr)
    );
    let next = read_build_loop_state(temp.path())?;
    assert_eq!(next.objectives[0].status, ObjectiveStatus::Packetized);
    let evidence =
        read_workbench_application_evidence(temp.path(), "blueprint.operation.cli-apply")?;
    assert!(evidence.post_state_hash.is_some());

    let stale = blueprint(
        temp.path(),
        &[
            "workbench",
            "apply",
            "--operation",
            "blueprint.operation.cli-stale@1",
            "--target",
            "blueprint.objective.cli-apply@1",
            "--expected-state-hash",
            &hash,
            "--objective-status",
            "stale",
            "--rationale",
            "stale proposal",
        ],
    )?;
    assert!(stale.status.success());
    let unchanged = read_build_loop_state(temp.path())?;
    assert_eq!(unchanged, next);
    let stale_evidence =
        read_workbench_application_evidence(temp.path(), "blueprint.operation.cli-stale")?;
    assert!(stale_evidence.post_state_hash.is_none());
    assert_eq!(
        stale_evidence.result.reason.as_deref(),
        Some("source_artifact_hash does not match current authoritative state")
    );
    Ok(())
}

#[test]
fn workbench_select_returns_highest_priority_ready_objective_without_writing()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let init = blueprint(temp.path(), &["init"])?;
    assert!(init.status.success());
    let node = |id: &str| {
        Ok::<_, Box<dyn std::error::Error>>(NodeRef {
            id: NodeId::new(id)?,
            version: TermVersion::new(1)?,
        })
    };
    let mut low = BuildObjective {
        objective: node("blueprint.objective.low")?,
        source_outcome: node("blueprint.outcome.low")?,
        proof_obligations: Vec::new(),
        decisions: Vec::new(),
        architecture_change: Vec::new(),
        dependency_closure: Vec::new(),
        expected_repository_delta: Vec::new(),
        completion_evidence: Vec::new(),
        reversibility: Reversibility::Reversible,
        priority: "1".to_owned(),
        risk: "low".to_owned(),
        status: ObjectiveStatus::Ready,
    };
    let mut high = low.clone();
    high.objective = node("blueprint.objective.high")?;
    high.priority = "9".to_owned();
    low.status = ObjectiveStatus::Ready;
    let state = BuildLoopState {
        horizon: node("blueprint.horizon.select")?,
        active_milestone: "m10-operational-workbench".to_owned(),
        objectives: vec![low, high.clone()],
        executions: Vec::new(),
        stop_reason: None,
    };
    write_build_loop_state(temp.path(), &canonical_build_loop_state_bytes(&state)?)?;
    let before = fs::read(temp.path().join(".blueprint/loop/state-v1.json"))?;
    let selected = blueprint(temp.path(), &["workbench", "select"])?;
    assert!(
        selected.status.success(),
        "{}",
        String::from_utf8_lossy(&selected.stderr)
    );
    assert!(String::from_utf8(selected.stdout)?.contains("blueprint.objective.high"));
    let after = fs::read(temp.path().join(".blueprint/loop/state-v1.json"))?;
    assert_eq!(before, after);
    Ok(())
}

#[test]
fn graph_queries_and_stale_gate_are_observable() -> Result<(), Box<dyn std::error::Error>> {
    let temp = tempfile::tempdir()?;
    let init = blueprint(temp.path(), &["init"])?;
    assert!(init.status.success());
    fs::write(
        temp.path().join(".blueprint/terms/semantic-term-v1.md"),
        term_source(),
    )?;
    fs::write(
        temp.path().join(".blueprint/goals/demo-v1.md"),
        goal_source(),
    )?;
    fs::write(
        temp.path().join(".blueprint/graph/nodes/decision-v1.md"),
        graph_node_source(),
    )?;
    fs::write(
        temp.path().join(".blueprint/graph/edges/term-goal.md"),
        term_goal_edge_source(),
    )?;
    fs::write(
        temp.path().join(".blueprint/graph/edges/goal-decision.md"),
        goal_decision_edge_source(),
    )?;

    let first = blueprint(temp.path(), &["graph", "compile"])?;
    let second = blueprint(temp.path(), &["graph", "compile"])?;
    assert!(first.status.success());
    assert_eq!(first.stdout, second.stdout);
    assert!(String::from_utf8_lossy(&first.stdout).contains("\"compiler_version\":\"0.2.0\""));

    let cone = blueprint(
        temp.path(),
        &[
            "graph",
            "depends-on",
            "--changed",
            "language.semantic-term@1",
        ],
    )?;
    assert!(cone.status.success());
    let cone = String::from_utf8(cone.stdout)?;
    assert!(cone.contains("blueprint.goal.demo"));
    assert!(cone.contains("blueprint.decision.demo"));

    let gated = blueprint(
        temp.path(),
        &[
            "graph",
            "invalidate",
            "--changed",
            "language.semantic-term@1",
            "--target",
            "blueprint.decision.demo@1",
        ],
    )?;
    assert!(!gated.status.success());
    assert!(String::from_utf8_lossy(&gated.stderr).contains("is stale and cannot compile"));
    Ok(())
}

#[test]
fn self_host_verify_compares_and_persists_frozen_corpus_evidence()
-> Result<(), Box<dyn std::error::Error>> {
    let trusted = tempfile::tempdir()?;
    let candidate = tempfile::tempdir()?;
    let source = "fixture/artifact.json";
    let bytes = b"trusted artifact\n";
    fs::create_dir_all(trusted.path().join("fixture"))?;
    fs::create_dir_all(candidate.path().join("fixture"))?;
    fs::write(trusted.path().join(source), bytes)?;
    fs::write(candidate.path().join(source), bytes)?;
    let artifact = NodeRef {
        id: NodeId::new("blueprint.artifact.fixture")?,
        version: TermVersion::new(1)?,
    };
    let manifest = build_frozen_corpus_manifest(
        "trusted-compiler",
        &[(artifact, source.to_owned(), bytes.to_vec())],
    )?;
    let manifest_bytes = canonical_frozen_corpus_manifest_bytes(&manifest)?;
    write_frozen_corpus_manifest(trusted.path(), &manifest_bytes)?;

    let first = blueprint(
        trusted.path(),
        &[
            "self-host",
            "verify",
            "--candidate-root",
            candidate.path().to_str().ok_or("candidate path")?,
            "--candidate-compiler",
            "candidate-compiler",
            "--persist",
        ],
    )?;
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    assert!(String::from_utf8(first.stdout)?.contains("\"eligible_for_review\":true"));
    let report = read_differential_report(trusted.path(), "candidate-compiler")?;
    assert!(report.eligible_for_review);

    let bridge = blueprint(
        trusted.path(),
        &[
            "self-host",
            "verify",
            "--candidate-root",
            candidate.path().to_str().ok_or("candidate path")?,
            "--candidate-compiler",
            "candidate-compiler",
            "--bridge",
            "--persist",
        ],
    )?;
    assert!(bridge.status.success());
    assert!(String::from_utf8(bridge.stdout)?.contains("\"artifact_hash\":"));
    assert!(read_trusted_validator_artifact(trusted.path())?.eligible_for_review);

    fs::write(candidate.path().join(source), b"changed artifact\n")?;
    let second = blueprint(
        trusted.path(),
        &[
            "self-host",
            "verify",
            "--candidate-root",
            candidate.path().to_str().ok_or("candidate path")?,
            "--candidate-compiler",
            "candidate-compiler",
        ],
    )?;
    assert!(second.status.success());
    let changed = String::from_utf8(second.stdout)?;
    assert!(changed.contains("output_difference_requires_review"));
    Ok(())
}

fn blueprint(
    root: &std::path::Path,
    arguments: &[&str],
) -> Result<std::process::Output, std::io::Error> {
    Command::new(env!("CARGO_BIN_EXE_blueprint"))
        .arg("--root")
        .arg(root)
        .args(arguments)
        .output()
}

fn term_source() -> &'static str {
    r#"+++
id = "language.semantic-term"
version = 1
status = "locked"
scope = ["blueprint-compiler"]
+++

# Semantic term

A phrase with reusable meaning.

## Exclusions

- Unresolved language.

## Implications

- Meaning remains stable.
"#
}

fn goal_source() -> &'static str {
    r#"+++
id = "blueprint.goal.demo"
version = 1
status = "draft"
governing_terms = [{ id = "language.semantic-term", version = 1 }]
decision_phrases = [{ phrase = "semantic term", blocking = true, term_id = "language.semantic-term", term_version = 1 }]
+++

# Demo

A deterministic goal exists.
"#
}

fn graph_node_source() -> &'static str {
    r#"+++
id = "blueprint.decision.demo"
version = 1
kind = "decision"
status = "current"
+++

# Demo decision

The demo remains file-authoritative.
"#
}

fn term_goal_edge_source() -> &'static str {
    r#"+++
id = "blueprint.edge.term-goal"
relationship = "GOVERNS"
from_id = "language.semantic-term"
from_version = 1
to_id = "blueprint.goal.demo"
to_version = 1
invalidation = "from_to"
+++

The semantic term governs the demo goal.
"#
}

fn goal_decision_edge_source() -> &'static str {
    r#"+++
id = "blueprint.edge.goal-decision"
relationship = "CONSTRAINS"
from_id = "blueprint.goal.demo"
from_version = 1
to_id = "blueprint.decision.demo"
to_version = 1
invalidation = "from_to"
+++

The demo goal constrains the demo decision.
"#
}
