use std::fs;
use std::process::Command;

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
    assert!(output.contains("\"artifact_hash\""));
    assert!(output.contains("\"implementation_ready\""));
    assert!(output.contains(
        "\"semantic_closure\":{\"detected_holes\":0,\"inventory_status\":\"incomplete\",\"closure_claim\":\"provisional\"}"
    ));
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
