use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const M0_ARTIFACT_HASH: &str = "f554c476ade44621a09b9e59621014cac155283aacbd7ef4f4f2d48135a862f4";
const M1_GRAPH_ARTIFACT_HASH: &str =
    "5677d4a5a6e64af2edabe4e4d1ece191f0e2c9b49fbb90fadb5abc5bd7a72ab0";
const CHANGED_TERM: &str = ".blueprint/terms/transitive-invalidation-v1.md";

#[test]
fn upstream_term_mutation_and_restoration_prove_m1_boundary()
-> Result<(), Box<dyn std::error::Error>> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or("workspace root is unavailable")?;
    let temp = tempfile::tempdir()?;
    let mutable_root = temp.path().join("mutable");
    copy_tree(
        &workspace.join(".blueprint"),
        &mutable_root.join(".blueprint"),
    )?;
    let accepted_terms = temp.path().join("accepted-terms");
    copy_tree(&mutable_root.join(".blueprint/terms"), &accepted_terms)?;

    let baseline_graph = successful_blueprint(&mutable_root, &["graph", "compile"])?;
    let duplicate_graph = successful_blueprint(&mutable_root, &["graph", "compile"])?;
    assert_eq!(baseline_graph, duplicate_graph);
    let baseline_hash = artifact_hash(&baseline_graph)?;

    let changed_path = mutable_root.join(CHANGED_TERM);
    let original_term = fs::read_to_string(&changed_path)?;
    let changed_term = original_term.replace(
        "A deterministic state transition",
        "A deterministic explicit state transition",
    );
    if changed_term == original_term {
        return Err("proof mutation did not change the selected semantic term".into());
    }
    fs::write(&changed_path, &changed_term)?;

    let lock_check = blueprint(
        &mutable_root,
        &["term", "validate", "--against", path_text(&accepted_terms)?],
    )?;
    assert!(!lock_check.status.success());
    assert!(String::from_utf8_lossy(&lock_check.stderr).contains("changed in place"));

    let changed_graph = successful_blueprint(&mutable_root, &["graph", "compile"])?;
    assert_ne!(baseline_hash, artifact_hash(&changed_graph)?);

    let cone = successful_blueprint(
        &mutable_root,
        &[
            "graph",
            "depends-on",
            "--changed",
            "blueprint.transitive-invalidation@1",
        ],
    )?;
    let cone: Value = serde_json::from_slice(&cone)?;
    assert_eq!(
        cone,
        serde_json::json!([
            {"id": "blueprint.decision.m1-file-authoritative", "version": 1},
            {"id": "blueprint.goal.m1-typed-graph-invalidation", "version": 1}
        ])
    );

    let stale_gate = blueprint(
        &mutable_root,
        &[
            "graph",
            "invalidate",
            "--changed",
            "blueprint.transitive-invalidation@1",
            "--target",
            "blueprint.decision.m1-file-authoritative@1",
        ],
    )?;
    assert!(!stale_gate.status.success());
    assert!(String::from_utf8_lossy(&stale_gate.stderr).contains("is stale and cannot compile"));

    fs::write(&changed_path, original_term)?;
    let restored_graph = successful_blueprint(&mutable_root, &["graph", "compile"])?;
    assert_eq!(baseline_graph, restored_graph);

    let signed_m0_root = temp.path().join("signed-m0");
    materialize_git_tree(workspace, "blueprint-m0-v0.1.0", &signed_m0_root)?;
    let signed_m0 = successful_blueprint(&signed_m0_root, &["compile"])?;
    assert_eq!(artifact_hash(&signed_m0)?, M0_ARTIFACT_HASH);

    let signed_m1_root = temp.path().join("signed-m1");
    materialize_git_tree(workspace, "blueprint-m1-v0.2.0", &signed_m1_root)?;
    let signed_m1 = successful_blueprint(&signed_m1_root, &["graph", "compile"])?;
    assert_eq!(artifact_hash(&signed_m1)?, M1_GRAPH_ARTIFACT_HASH);
    Ok(())
}

fn artifact_hash(bytes: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    let artifact: Value = serde_json::from_slice(bytes)?;
    artifact
        .get("artifact_hash")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| "artifact hash is missing".into())
}

fn successful_blueprint(
    root: &Path,
    arguments: &[&str],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let output = blueprint(root, arguments)?;
    if !output.status.success() {
        return Err(format!(
            "blueprint command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(output.stdout)
}

fn blueprint(root: &Path, arguments: &[&str]) -> Result<Output, std::io::Error> {
    Command::new(env!("CARGO_BIN_EXE_blueprint"))
        .arg("--root")
        .arg(root)
        .args(arguments)
        .output()
}

fn copy_tree(source: &Path, destination: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let source_path = entry.path();
        let destination_path = destination.join(entry.file_name());
        if source_path.is_dir() {
            copy_tree(&source_path, &destination_path)?;
        } else if source_path.is_file() {
            fs::copy(&source_path, &destination_path)?;
        } else {
            return Err(format!("unsupported source entry `{}`", source_path.display()).into());
        }
    }
    Ok(())
}

fn materialize_git_tree(
    workspace: &Path,
    revision: &str,
    destination: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let listing = Command::new("git")
        .current_dir(workspace)
        .args(["ls-tree", "-r", "--name-only", revision, "--", ".blueprint"])
        .output()?;
    if !listing.status.success() {
        return Err(String::from_utf8_lossy(&listing.stderr).into_owned().into());
    }
    let listing = String::from_utf8(listing.stdout)?;
    for relative in listing.lines() {
        let relative_path = PathBuf::from(relative);
        if relative_path.is_absolute()
            || relative_path
                .components()
                .any(|component| matches!(component, std::path::Component::ParentDir))
        {
            return Err(format!("unsafe Git tree path `{relative}`").into());
        }
        let object = format!("{revision}:{relative}");
        let contents = Command::new("git")
            .current_dir(workspace)
            .args(["show", &object])
            .output()?;
        if !contents.status.success() {
            return Err(String::from_utf8_lossy(&contents.stderr)
                .into_owned()
                .into());
        }
        let output_path = destination.join(relative_path);
        let parent = output_path
            .parent()
            .ok_or("materialized path has no parent")?;
        fs::create_dir_all(parent)?;
        fs::write(output_path, contents.stdout)?;
    }
    Ok(())
}

fn path_text(path: &Path) -> Result<&str, Box<dyn std::error::Error>> {
    path.to_str()
        .ok_or_else(|| format!("path `{}` is not UTF-8", path.display()).into())
}
