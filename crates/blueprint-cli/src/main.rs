//! Thin CLI adapter over deterministic Blueprint Compiler M0 operations.

use blueprint_domain::{
    DecisionPhrase, GoalId, GoalSource, GoalStatus, NodeId, NodeRef, ObjectiveStatus, TermId,
    TermRef, TermVersion, WorkbenchMutation, WorkbenchMutationProposal,
};
use blueprint_engine::{
    apply_workbench_mutation, canonical_artifact_bytes, canonical_graph_artifact_bytes,
    canonical_workbench_projection_bytes, compare_frozen_corpus, compile_graph, compile_project,
    compile_trusted_validator_artifact, compile_workbench_projection_with_operations,
    dependency_cone, invalidate_transitively, select_ready_objective, tests_for, unaffected_by,
    validate_compilation_targets, validate_frozen_corpus_manifest,
};
use blueprint_source::{
    SourceError, canonical_build_loop_state_bytes, canonical_differential_report_bytes,
    canonical_trusted_validator_artifact_bytes, canonical_workbench_application_evidence_bytes,
    initialize_project, load_graph, load_project, load_terms_dir,
    read_all_workbench_application_evidence, read_all_workbench_operation_results,
    read_build_loop_state, read_frozen_corpus_manifest, write_build_loop_state,
    write_differential_report, write_goal, write_trusted_validator_artifact,
    write_workbench_application_evidence, write_workbench_projection,
};
use blueprint_validation::{ValidationError, validate_locked_terms, validate_registry};
use clap::{Parser, Subcommand};
use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use thiserror::Error;

const M0_COMPILER_VERSION: &str = "0.1.0";
const M1_COMPILER_VERSION: &str = "0.2.0";

#[derive(Debug, Parser)]
#[command(
    name = "blueprint",
    version,
    about = "Deterministic Blueprint Compiler M0 and M1"
)]
struct Cli {
    /// Repository root containing `.blueprint`.
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Create empty authoritative semantic-source directories.
    Init,
    /// Validate semantic term source.
    Term {
        #[command(subcommand)]
        command: TermCommand,
    },
    /// Add or compile desired outcomes.
    Goal {
        #[command(subcommand)]
        command: GoalCommand,
    },
    /// Compile the complete M0 source tree to canonical JSON.
    Compile,
    /// Compile and query the explicit M1 typed graph.
    Graph {
        #[command(subcommand)]
        command: GraphCommand,
    },
    /// Verify a candidate compiler against Git-backed frozen corpus evidence.
    SelfHost {
        #[command(subcommand)]
        command: SelfHostCommand,
    },
    /// Produce a deterministic read-only workbench projection.
    Workbench {
        #[command(subcommand)]
        command: WorkbenchCommand,
    },
}

#[derive(Debug, Subcommand)]
enum WorkbenchCommand {
    /// Compile and persist the current authoritative projection.
    Snapshot {
        /// Active milestone shown in the projection.
        #[arg(long, default_value = "m10-operational-workbench")]
        active_milestone: String,
    },
    /// Select one ready objective or report the authoritative stop reason.
    Select,
    /// Apply one typed operation through the fixed BuildLoopState authority gate.
    Apply {
        /// Stable operation identity in `node.id@version` form.
        #[arg(long)]
        operation: String,
        /// Exact target record in `node.id@version` form.
        #[arg(long)]
        target: String,
        /// Expected canonical pre-state hash.
        #[arg(long)]
        expected_state_hash: String,
        /// Transition to an M10 milestone.
        #[arg(long)]
        milestone: Option<String>,
        /// Objective lifecycle status (`packetized` or `stale`).
        #[arg(long)]
        objective_status: Option<String>,
        /// Human-readable rationale retained in evidence.
        #[arg(long)]
        rationale: String,
    },
}

#[derive(Debug, Subcommand)]
enum TermCommand {
    /// Validate schema, duplicates, and optional accepted-baseline immutability.
    Validate {
        /// Accepted baseline terms directory selected by the caller or Git workflow.
        #[arg(long)]
        against: Option<PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum GoalCommand {
    /// Add one canonical desired-outcome source record.
    Add {
        /// Stable dot-separated goal ID.
        #[arg(long)]
        id: String,
        /// Human-readable goal heading.
        #[arg(long)]
        title: String,
        /// Observable outcome statement.
        #[arg(long)]
        outcome: String,
        /// Governing exact term reference in `id@version` form.
        #[arg(long = "term")]
        governing_terms: Vec<String>,
        /// Blocking phrase, optionally resolved as `phrase=term.id@version`.
        #[arg(long = "phrase")]
        blocking_phrases: Vec<String>,
        /// Non-blocking phrase, optionally resolved as `phrase=term.id@version`.
        #[arg(long = "non-blocking-phrase")]
        non_blocking_phrases: Vec<String>,
    },
    /// Compile one goal or every goal when `--id` is omitted.
    Compile {
        /// Optional exact goal ID filter.
        #[arg(long)]
        id: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
enum GraphCommand {
    /// Compile the complete typed graph to canonical JSON.
    Compile,
    /// Return the exact transitive dependency cone of one changed node.
    DependsOn {
        /// Exact changed node reference in `node.id@version` form.
        #[arg(long)]
        changed: String,
    },
    /// Return nodes outside both the changed root and its dependency cone.
    UnaffectedBy {
        /// Exact changed node reference in `node.id@version` form.
        #[arg(long)]
        changed: String,
    },
    /// Return nodes explicitly connected to a requirement by `TESTS` edges.
    TestsFor {
        /// Exact requirement node reference in `node.id@version` form.
        #[arg(long)]
        requirement: String,
    },
    /// Apply transitive invalidation and emit the resulting graph artifact.
    Invalidate {
        /// Exact changed node reference in `node.id@version` form.
        #[arg(long)]
        changed: String,
        /// Optional targets that must remain current for this command to succeed.
        #[arg(long = "target")]
        targets: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
enum SelfHostCommand {
    /// Compare candidate source artifacts against the trusted manifest.
    Verify {
        /// Candidate repository root whose manifest source paths are read.
        #[arg(long)]
        candidate_root: PathBuf,
        /// Candidate compiler identity recorded in the differential report.
        #[arg(long)]
        candidate_compiler: String,
        /// Persist the canonical report under `.blueprint/differential`.
        #[arg(long)]
        persist: bool,
        /// Emit the version-independent trusted-validator bridge artifact.
        #[arg(long)]
        bridge: bool,
    },
}

#[derive(Debug, Error)]
enum CliError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Engine(#[from] blueprint_engine::EngineError),
    #[error(transparent)]
    Corpus(#[from] blueprint_engine::CorpusValidationError),
    #[error(transparent)]
    TrustedValidator(#[from] blueprint_engine::TrustedValidatorError),
    #[error(transparent)]
    Identifier(#[from] blueprint_domain::IdentifierError),
    #[error(transparent)]
    Version(#[from] blueprint_domain::VersionError),
    #[error("invalid exact term reference `{0}`; expected `term.id@positive-version`")]
    InvalidTermReference(String),
    #[error("invalid exact node reference `{0}`; expected `node.id@positive-version`")]
    InvalidNodeReference(String),
    #[error("decision phrase must not be empty")]
    EmptyPhrase,
    #[error("invalid workbench operation: {0}")]
    InvalidOperation(String),
    #[error("compiled goal `{0}` was not found")]
    GoalNotFound(GoalId),
    #[error("output failed: {0}")]
    Output(#[from] io::Error),
    #[error("JSON serialization failed: {0}")]
    Serialization(String),
    #[error("frozen corpus source path `{0}` must be relative and cannot contain `..`")]
    InvalidCorpusSource(String),
}

fn main() -> ExitCode {
    match execute(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn execute(cli: Cli) -> Result<(), CliError> {
    match cli.command {
        Command::Init => {
            initialize_project(&cli.root)?;
            write_line("initialized semantic and graph source directories")
        }
        Command::Term {
            command: TermCommand::Validate { against },
        } => {
            let terms_dir = cli.root.join(".blueprint/terms");
            let current = load_terms_dir(&terms_dir)?;
            validate_registry(&current)?;
            if let Some(baseline_path) = against {
                let baseline = load_terms_dir(&baseline_path)?;
                validate_locked_terms(&baseline, &current)?;
            }
            write_line(&format!("validated {} semantic term(s)", current.len()))
        }
        Command::Goal {
            command:
                GoalCommand::Add {
                    id,
                    title,
                    outcome,
                    governing_terms,
                    blocking_phrases,
                    non_blocking_phrases,
                },
        } => {
            let mut governing = governing_terms
                .iter()
                .map(|value| parse_term_ref(value))
                .collect::<Result<BTreeSet<_>, CliError>>()?;
            let mut phrases = blocking_phrases
                .iter()
                .map(|value| parse_phrase(value, true))
                .chain(
                    non_blocking_phrases
                        .iter()
                        .map(|value| parse_phrase(value, false)),
                )
                .collect::<Result<Vec<_>, CliError>>()?;
            for term in phrases.iter().filter_map(|phrase| phrase.term.clone()) {
                governing.insert(term);
            }
            phrases.sort_by(|left, right| {
                (&left.phrase, &left.term, left.blocking).cmp(&(
                    &right.phrase,
                    &right.term,
                    right.blocking,
                ))
            });
            let goal = GoalSource {
                id: GoalId::new(id)?,
                version: TermVersion::new(1)?,
                status: GoalStatus::Draft,
                title: required_cli_text(title, "title")?,
                outcome: required_cli_text(outcome, "outcome")?,
                governing_terms: governing.into_iter().collect(),
                decision_phrases: phrases,
            };
            let path = write_goal(&cli.root, &goal)?;
            write_line(&format!("wrote {}", path.display()))
        }
        Command::Goal {
            command: GoalCommand::Compile { id },
        } => {
            let filter = id.map(GoalId::new).transpose()?;
            let artifact = compile_project(load_project(&cli.root)?, M0_COMPILER_VERSION)?;
            let goals = match filter.as_ref() {
                Some(id) => artifact
                    .goals
                    .into_iter()
                    .filter(|goal| &goal.goal_id == id)
                    .collect::<Vec<_>>(),
                None => artifact.goals,
            };
            if let Some(id) = filter.as_ref()
                && goals.is_empty()
            {
                return Err(CliError::GoalNotFound(id.clone()));
            }
            let mut bytes = serde_json::to_vec(&goals)
                .map_err(|error| CliError::Serialization(error.to_string()))?;
            bytes.push(b'\n');
            write_bytes(&bytes)
        }
        Command::Compile => {
            let artifact = compile_project(load_project(&cli.root)?, M0_COMPILER_VERSION)?;
            write_bytes(&canonical_artifact_bytes(&artifact)?)
        }
        Command::Graph {
            command: GraphCommand::Compile,
        } => {
            let artifact = compile_graph(load_graph(&cli.root)?, M1_COMPILER_VERSION)?;
            write_bytes(&canonical_graph_artifact_bytes(&artifact)?)
        }
        Command::Graph {
            command: GraphCommand::DependsOn { changed },
        } => {
            let graph = load_graph(&cli.root)?;
            write_json(&dependency_cone(&graph, &parse_node_ref(&changed)?)?)
        }
        Command::Graph {
            command: GraphCommand::UnaffectedBy { changed },
        } => {
            let graph = load_graph(&cli.root)?;
            write_json(&unaffected_by(&graph, &parse_node_ref(&changed)?)?)
        }
        Command::Graph {
            command: GraphCommand::TestsFor { requirement },
        } => {
            let graph = load_graph(&cli.root)?;
            write_json(&tests_for(&graph, &parse_node_ref(&requirement)?)?)
        }
        Command::Graph {
            command: GraphCommand::Invalidate { changed, targets },
        } => {
            let graph = load_graph(&cli.root)?;
            let result = invalidate_transitively(&graph, &parse_node_ref(&changed)?)?;
            let targets = targets
                .iter()
                .map(|target| parse_node_ref(target))
                .collect::<Result<Vec<_>, CliError>>()?;
            validate_compilation_targets(&result.graph, &targets)?;
            let artifact = compile_graph(result.graph, M1_COMPILER_VERSION)?;
            write_bytes(&canonical_graph_artifact_bytes(&artifact)?)
        }
        Command::SelfHost {
            command:
                SelfHostCommand::Verify {
                    candidate_root,
                    candidate_compiler,
                    persist,
                    bridge,
                },
        } => {
            let manifest = read_frozen_corpus_manifest(&cli.root)?;
            validate_frozen_corpus_manifest(&manifest)?;
            let mut candidate_entries = Vec::with_capacity(manifest.entries.len());
            for entry in &manifest.entries {
                let source = std::path::Path::new(&entry.source);
                if source.is_absolute()
                    || source
                        .components()
                        .any(|component| matches!(component, std::path::Component::ParentDir))
                {
                    return Err(CliError::InvalidCorpusSource(entry.source.clone()));
                }
                let bytes = std::fs::read(candidate_root.join(source)).map_err(|source_error| {
                    SourceError::Io {
                        path: candidate_root.join(source),
                        source: source_error,
                    }
                })?;
                candidate_entries.push((entry.artifact.clone(), bytes));
            }
            let report = compare_frozen_corpus(&manifest, &candidate_compiler, &candidate_entries);
            if bridge {
                let artifact = compile_trusted_validator_artifact(&manifest, &report)?;
                let bytes = canonical_trusted_validator_artifact_bytes(&artifact)?;
                if persist {
                    write_trusted_validator_artifact(&cli.root, &artifact, &bytes)?;
                }
                write_bytes(&bytes)
            } else {
                let bytes = canonical_differential_report_bytes(&report)?;
                if persist {
                    write_differential_report(&cli.root, &report, &bytes)?;
                }
                write_bytes(&bytes)
            }
        }
        Command::Workbench {
            command: WorkbenchCommand::Snapshot { active_milestone },
        } => {
            let graph = if cli.root.join(".blueprint/graph").is_dir() {
                Some(load_graph(&cli.root)?)
            } else {
                None
            };
            let loop_state = if cli.root.join(".blueprint/loop/state-v1.json").is_file() {
                Some(read_build_loop_state(&cli.root)?)
            } else {
                None
            };
            let application_evidence = read_all_workbench_application_evidence(&cli.root)?;
            let operation_results = read_all_workbench_operation_results(&cli.root)?;
            let projection = compile_workbench_projection_with_operations(
                load_project(&cli.root)?,
                graph,
                loop_state,
                application_evidence,
                operation_results,
                env!("CARGO_PKG_VERSION"),
                &active_milestone,
            )?;
            let bytes = canonical_workbench_projection_bytes(&projection)
                .map_err(|error| CliError::Serialization(error.to_string()))?;
            let path = write_workbench_projection(&cli.root, &bytes)?;
            write_line(&format!("wrote {}", path.display()))
        }
        Command::Workbench {
            command: WorkbenchCommand::Select,
        } => {
            let state = read_build_loop_state(&cli.root)?;
            write_json(&select_ready_objective(&state)?)
        }
        Command::Workbench {
            command:
                WorkbenchCommand::Apply {
                    operation,
                    target,
                    expected_state_hash,
                    milestone,
                    objective_status,
                    rationale,
                },
        } => {
            let mutation = match (milestone, objective_status) {
                (Some(milestone), None) => WorkbenchMutation::SetActiveMilestone { milestone },
                (None, Some(status)) => WorkbenchMutation::SetObjectiveStatus {
                    status: parse_objective_status(&status)?,
                },
                (None, None) => {
                    return Err(CliError::InvalidOperation(
                        "one transition is required".to_owned(),
                    ));
                }
                (Some(_), Some(_)) => {
                    return Err(CliError::InvalidOperation(
                        "transitions are mutually exclusive".to_owned(),
                    ));
                }
            };
            let proposal = WorkbenchMutationProposal {
                schema_version: 1,
                operation: parse_node_ref(&operation)?,
                target: parse_node_ref(&target)?,
                mutation,
                source_artifact_hash: expected_state_hash,
                rationale: required_cli_text(rationale, "rationale")?,
            };
            let state = read_build_loop_state(&cli.root)?;
            let (next, evidence) = apply_workbench_mutation(&state, proposal)?;
            let evidence_bytes = canonical_workbench_application_evidence_bytes(&evidence)
                .map_err(|error| CliError::Serialization(error.to_string()))?;
            write_workbench_application_evidence(&cli.root, &evidence, &evidence_bytes)?;
            if let Some(next) = next {
                let state_bytes = canonical_build_loop_state_bytes(&next)?;
                write_build_loop_state(&cli.root, &state_bytes)?;
            }
            write_bytes(&evidence_bytes)
        }
    }
}

fn parse_objective_status(value: &str) -> Result<ObjectiveStatus, CliError> {
    match value {
        "packetized" => Ok(ObjectiveStatus::Packetized),
        "stale" => Ok(ObjectiveStatus::Stale),
        _ => Err(CliError::InvalidOperation(
            "objective status must be `packetized` or `stale`".to_owned(),
        )),
    }
}

fn parse_term_ref(value: &str) -> Result<TermRef, CliError> {
    let Some((id, version)) = value.rsplit_once('@') else {
        return Err(CliError::InvalidTermReference(value.to_owned()));
    };
    let version = version
        .parse::<u32>()
        .map_err(|_| CliError::InvalidTermReference(value.to_owned()))?;
    Ok(TermRef {
        id: TermId::new(id)?,
        version: TermVersion::new(version)?,
    })
}

fn parse_node_ref(value: &str) -> Result<NodeRef, CliError> {
    let Some((id, version)) = value.rsplit_once('@') else {
        return Err(CliError::InvalidNodeReference(value.to_owned()));
    };
    let version = version
        .parse::<u32>()
        .map_err(|_| CliError::InvalidNodeReference(value.to_owned()))?;
    Ok(NodeRef {
        id: NodeId::new(id)?,
        version: TermVersion::new(version)?,
    })
}

fn parse_phrase(value: &str, blocking: bool) -> Result<DecisionPhrase, CliError> {
    let (phrase, term) = match value.rsplit_once('=') {
        Some((phrase, reference)) => (phrase, Some(parse_term_ref(reference)?)),
        None => (value, None),
    };
    let phrase = phrase.trim();
    if phrase.is_empty() {
        return Err(CliError::EmptyPhrase);
    }
    Ok(DecisionPhrase {
        phrase: phrase.to_owned(),
        blocking,
        term,
    })
}

fn required_cli_text(value: String, field: &'static str) -> Result<String, CliError> {
    let value = value.trim().to_owned();
    if value.is_empty() {
        return Err(CliError::Source(SourceError::MissingRequired { field }));
    }
    Ok(value)
}

fn write_line(value: &str) -> Result<(), CliError> {
    let mut bytes = value.as_bytes().to_vec();
    bytes.push(b'\n');
    write_bytes(&bytes)
}

fn write_json(value: &impl serde::Serialize) -> Result<(), CliError> {
    let mut bytes =
        serde_json::to_vec(value).map_err(|error| CliError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    write_bytes(&bytes)
}

fn write_bytes(bytes: &[u8]) -> Result<(), CliError> {
    let mut stdout = io::stdout().lock();
    stdout.write_all(bytes)?;
    Ok(())
}
