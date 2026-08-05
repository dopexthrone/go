//! Deterministic Markdown/TOML source parsing and canonical rendering.

use blueprint_domain::{
    ActionPacket, ArchitectureKind, ArchitectureNode, ArchitectureRelationship,
    ArchitectureSnapshot, BuildLoopState, BuildObjective, ContinuationRecord, DecisionKernel,
    DecisionPhrase, DerivationProvenance, DifferentialReport, EdgeId, ExecutionRecord,
    FrozenCorpusManifest, GoalId, GoalSource, GoalStatus, GraphEdge, GraphNode, GraphState,
    IdentifierError, InvalidationDirection, NodeId, NodeKind, NodeRef, NodeStatus,
    OutcomeProofContract, ProjectSource, QuestionId, Relationship, RepositoryChangeCone,
    RepositoryFact, RepositoryFactKind, RepositoryIndex, ResolutionPacket, SelfHostingPromotion,
    SelfHostingReview, SemanticTerm, SourceHash, SourceRef, TermId, TermRef, TermStatus,
    TermVersion, TrustedValidatorArtifact, WorkbenchApplicationEvidence, WorkbenchOperationResult,
    WorkbenchProjection,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use thiserror::Error;

/// M0 source-format failures with file context supplied by directory loaders.
#[derive(Debug, Error)]
pub enum SourceError {
    /// A source file could not be read or written.
    #[error("source I/O failed at `{path}`: {source}")]
    Io {
        /// Path whose operation failed.
        path: PathBuf,
        /// Operating-system failure.
        #[source]
        source: std::io::Error,
    },
    /// The Markdown file did not contain a complete TOML front-matter envelope.
    #[error("source must begin and end TOML front matter with `+++`")]
    InvalidEnvelope,
    /// TOML did not deserialize into the exact M0 schema.
    #[error("invalid {kind} TOML front matter: {message}")]
    InvalidToml {
        /// Source record kind.
        kind: &'static str,
        /// Parser detail.
        message: String,
    },
    /// A required Markdown value or section was absent.
    #[error("missing required {field}")]
    MissingRequired {
        /// Required schema field.
        field: &'static str,
    },
    /// A term body used a section M0 cannot preserve.
    #[error("unsupported term section `{0}`")]
    UnsupportedSection(String),
    /// A definition section contained non-list content.
    #[error("section `{section}` must contain only `- ` list items")]
    InvalidSectionBody {
        /// Section containing invalid content.
        section: String,
    },
    /// A decision phrase supplied only half of an exact term reference.
    #[error("decision phrase `{phrase}` must supply both term_id and term_version, or neither")]
    PartialTermReference {
        /// Phrase with an incomplete reference.
        phrase: String,
    },
    /// A semantic-source directory contained an unsupported file.
    #[error("unsupported semantic-source entry `{0}`; only Markdown files are allowed")]
    UnsupportedEntry(PathBuf),
    /// A graph identity, path, or derived digest violated a domain invariant.
    #[error(transparent)]
    Identifier(#[from] IdentifierError),
    /// A bounded Git or validation command failed at the execution boundary.
    #[error("execution command `{command}` failed: {message}")]
    Command {
        /// Command text captured for the execution record.
        command: String,
        /// Exit or process failure detail.
        message: String,
    },
    /// A discovered graph source was not beneath the selected repository root.
    #[error("graph source `{path}` is outside repository root `{root}`")]
    SourceOutsideRoot {
        /// Source path that could not be made repository-relative.
        path: PathBuf,
        /// Selected repository root.
        root: PathBuf,
    },
    /// A repository-relative path could not be represented by the canonical UTF-8 schema.
    #[error("graph source path `{0}` is not valid UTF-8")]
    NonUtf8Source(PathBuf),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct TermFrontMatter {
    id: TermId,
    version: TermVersion,
    status: TermStatus,
    scope: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GoalFrontMatter {
    id: GoalId,
    version: TermVersion,
    status: GoalStatus,
    governing_terms: Vec<TermRef>,
    decision_phrases: Vec<RawDecisionPhrase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDecisionPhrase {
    phrase: String,
    blocking: bool,
    term_id: Option<TermId>,
    term_version: Option<TermVersion>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphNodeFrontMatter {
    id: NodeId,
    version: TermVersion,
    kind: NodeKind,
    status: NodeStatus,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphEdgeFrontMatter {
    id: EdgeId,
    relationship: Relationship,
    from_id: NodeId,
    from_version: TermVersion,
    to_id: NodeId,
    to_version: TermVersion,
    invalidation: InvalidationDirection,
}

struct ParsedTermBody {
    title: String,
    definition: String,
    sections: BTreeMap<String, Vec<String>>,
}

/// Parses one semantic term from Markdown with TOML front matter.
pub fn parse_term(input: &str) -> Result<SemanticTerm, SourceError> {
    let (front_matter, body) = split_envelope(input)?;
    let raw: TermFrontMatter =
        toml::from_str(&front_matter).map_err(|error| SourceError::InvalidToml {
            kind: "term",
            message: error.to_string(),
        })?;
    let parsed_body = parse_term_body(&body)?;
    let exclusions = required_section(&parsed_body.sections, "Exclusions")?;
    let implications = required_section(&parsed_body.sections, "Implications")?;
    let examples = parsed_body
        .sections
        .get("Examples")
        .cloned()
        .unwrap_or_default();
    let counterexamples = parsed_body
        .sections
        .get("Counterexamples")
        .cloned()
        .unwrap_or_default();

    let mut scope = normalize_list(raw.scope, "scope")?;
    let mut exclusions = normalize_list(exclusions, "exclusions")?;
    let mut implications = normalize_list(implications, "implications")?;
    let mut examples = normalize_optional_list(examples)?;
    let mut counterexamples = normalize_optional_list(counterexamples)?;
    scope.sort();
    exclusions.sort();
    implications.sort();
    examples.sort();
    counterexamples.sort();

    Ok(SemanticTerm {
        id: raw.id,
        version: raw.version,
        status: raw.status,
        scope,
        title: parsed_body.title,
        definition: parsed_body.definition,
        exclusions,
        implications,
        examples,
        counterexamples,
    })
}

/// Parses one desired outcome from Markdown with TOML front matter.
pub fn parse_goal(input: &str) -> Result<GoalSource, SourceError> {
    let (front_matter, body) = split_envelope(input)?;
    let raw: GoalFrontMatter =
        toml::from_str(&front_matter).map_err(|error| SourceError::InvalidToml {
            kind: "goal",
            message: error.to_string(),
        })?;
    let (title, outcome) = parse_goal_body(&body)?;
    let mut governing_terms = raw.governing_terms;
    governing_terms.sort();

    let mut decision_phrases = raw
        .decision_phrases
        .into_iter()
        .map(|phrase| {
            let phrase_text = required_text(phrase.phrase, "decision phrase")?;
            let term = match (phrase.term_id, phrase.term_version) {
                (Some(id), Some(version)) => Some(TermRef { id, version }),
                (None, None) => None,
                _ => {
                    return Err(SourceError::PartialTermReference {
                        phrase: phrase_text,
                    });
                }
            };
            Ok(DecisionPhrase {
                phrase: phrase_text,
                blocking: phrase.blocking,
                term,
            })
        })
        .collect::<Result<Vec<_>, SourceError>>()?;
    decision_phrases.sort_by(|left, right| {
        (&left.phrase, &left.term, left.blocking).cmp(&(&right.phrase, &right.term, right.blocking))
    });

    Ok(GoalSource {
        id: raw.id,
        version: raw.version,
        status: raw.status,
        title,
        outcome,
        governing_terms,
        decision_phrases,
    })
}

/// Renders a semantic term in the canonical M0 source form.
#[must_use]
pub fn render_term(term: &SemanticTerm) -> String {
    let mut scope = term.scope.clone();
    let mut exclusions = term.exclusions.clone();
    let mut implications = term.implications.clone();
    let mut examples = term.examples.clone();
    let mut counterexamples = term.counterexamples.clone();
    scope.sort();
    exclusions.sort();
    implications.sort();
    examples.sort();
    counterexamples.sort();

    let mut output = String::new();
    output.push_str("+++\n");
    output.push_str(&format!("id = {}\n", toml_string(term.id.as_str())));
    output.push_str(&format!("version = {}\n", term.version.get()));
    output.push_str(&format!(
        "status = {}\n",
        toml_string(term_status(term.status))
    ));
    output.push_str(&format!("scope = {}\n", render_string_array(&scope)));
    output.push_str("+++\n\n# ");
    output.push_str(term.title.trim());
    output.push_str("\n\n");
    output.push_str(term.definition.trim());
    render_section(&mut output, "Exclusions", &exclusions);
    render_section(&mut output, "Implications", &implications);
    if !examples.is_empty() {
        render_section(&mut output, "Examples", &examples);
    }
    if !counterexamples.is_empty() {
        render_section(&mut output, "Counterexamples", &counterexamples);
    }
    output.push('\n');
    output
}

/// Renders a desired outcome in the canonical M0 source form.
#[must_use]
pub fn render_goal(goal: &GoalSource) -> String {
    let mut governing_terms = goal.governing_terms.clone();
    governing_terms.sort();
    let mut phrases = goal.decision_phrases.clone();
    phrases.sort_by(|left, right| {
        (&left.phrase, &left.term, left.blocking).cmp(&(&right.phrase, &right.term, right.blocking))
    });

    let governing = governing_terms
        .iter()
        .map(|term| {
            format!(
                "{{ id = {}, version = {} }}",
                toml_string(term.id.as_str()),
                term.version.get()
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    let decision_phrases = phrases
        .iter()
        .map(|phrase| {
            let base = format!(
                "phrase = {}, blocking = {}",
                toml_string(&phrase.phrase),
                phrase.blocking
            );
            match &phrase.term {
                Some(term) => format!(
                    "{{ {base}, term_id = {}, term_version = {} }}",
                    toml_string(term.id.as_str()),
                    term.version.get()
                ),
                None => format!("{{ {base} }}"),
            }
        })
        .collect::<Vec<_>>()
        .join(", ");

    format!(
        "+++\nid = {}\nversion = {}\nstatus = {}\ngoverning_terms = [{}]\ndecision_phrases = [{}]\n+++\n\n# {}\n\n{}\n",
        toml_string(goal.id.as_str()),
        goal.version.get(),
        toml_string(goal_status(goal.status)),
        governing,
        decision_phrases,
        goal.title.trim(),
        goal.outcome.trim()
    )
}

/// Parses one explicit graph node and binds it to canonical source bytes.
pub fn parse_graph_node(input: &str, source: SourceRef) -> Result<GraphNode, SourceError> {
    let (front_matter, body) = split_envelope(input)?;
    let raw: GraphNodeFrontMatter =
        toml::from_str(&front_matter).map_err(|error| SourceError::InvalidToml {
            kind: "graph node",
            message: error.to_string(),
        })?;
    let (title, statement) = parse_record_body(&body, "statement")?;
    let mut node = GraphNode {
        id: raw.id,
        version: raw.version,
        kind: raw.kind,
        status: raw.status,
        source,
        source_hash: source_hash(b"")?,
        title,
        statement,
    };
    node.source_hash = source_hash(render_graph_node(&node).as_bytes())?;
    Ok(node)
}

/// Renders one explicit graph node without its derived source path or hash.
#[must_use]
pub fn render_graph_node(node: &GraphNode) -> String {
    format!(
        "+++\nid = {}\nversion = {}\nkind = {}\nstatus = {}\n+++\n\n# {}\n\n{}\n",
        toml_string(node.id.as_str()),
        node.version.get(),
        toml_string(node_kind(node.kind)),
        toml_string(node_status(node.status)),
        node.title.trim(),
        node.statement.trim()
    )
}

/// Parses one explicit graph edge from Markdown/TOML source.
pub fn parse_graph_edge(input: &str, source: SourceRef) -> Result<GraphEdge, SourceError> {
    let (front_matter, body) = split_envelope(input)?;
    let raw: GraphEdgeFrontMatter =
        toml::from_str(&front_matter).map_err(|error| SourceError::InvalidToml {
            kind: "graph edge",
            message: error.to_string(),
        })?;
    Ok(GraphEdge {
        id: raw.id,
        relationship: raw.relationship,
        from: NodeRef {
            id: raw.from_id,
            version: raw.from_version,
        },
        to: NodeRef {
            id: raw.to_id,
            version: raw.to_version,
        },
        invalidation: raw.invalidation,
        source,
        rationale: required_text(body, "edge rationale")?,
    })
}

/// Renders one explicit graph edge in canonical source form.
#[must_use]
pub fn render_graph_edge(edge: &GraphEdge) -> String {
    format!(
        concat!(
            "+++\n",
            "id = {}\n",
            "relationship = {}\n",
            "from_id = {}\n",
            "from_version = {}\n",
            "to_id = {}\n",
            "to_version = {}\n",
            "invalidation = {}\n",
            "+++\n\n",
            "{}\n"
        ),
        toml_string(edge.id.as_str()),
        toml_string(relationship(edge.relationship)),
        toml_string(edge.from.id.as_str()),
        edge.from.version.get(),
        toml_string(edge.to.id.as_str()),
        edge.to.version.get(),
        toml_string(invalidation_direction(edge.invalidation)),
        edge.rationale.trim()
    )
}

/// Loads and sorts all terms from a strict Markdown directory.
pub fn load_terms_dir(path: &Path) -> Result<Vec<SemanticTerm>, SourceError> {
    let entries = sorted_markdown_entries(path)?;
    let mut terms = entries
        .into_iter()
        .map(|entry| read_to_string(&entry).and_then(|source| parse_term(&source)))
        .collect::<Result<Vec<_>, SourceError>>()?;
    terms.sort_by(|left, right| (&left.id, left.version).cmp(&(&right.id, right.version)));
    Ok(terms)
}

/// Loads and sorts all goals from a strict Markdown directory.
pub fn load_goals_dir(path: &Path) -> Result<Vec<GoalSource>, SourceError> {
    let entries = sorted_markdown_entries(path)?;
    let mut goals = entries
        .into_iter()
        .map(|entry| read_to_string(&entry).and_then(|source| parse_goal(&source)))
        .collect::<Result<Vec<_>, SourceError>>()?;
    goals.sort_by(|left, right| (&left.id, left.version).cmp(&(&right.id, right.version)));
    Ok(goals)
}

/// Loads the M0 `.blueprint` source tree beneath a repository root.
pub fn load_project(root: &Path) -> Result<ProjectSource, SourceError> {
    let source_root = root.join(".blueprint");
    Ok(ProjectSource {
        terms: load_terms_dir(&source_root.join("terms"))?,
        goals: load_goals_dir(&source_root.join("goals"))?,
    })
}

/// Loads M0 semantic records plus explicit M1 graph records into typed graph state.
pub fn load_graph(root: &Path) -> Result<GraphState, SourceError> {
    let source_root = root.join(".blueprint");
    let mut nodes = Vec::new();

    for entry in sorted_markdown_entries(&source_root.join("terms"))? {
        let input = read_to_string(&entry)?;
        let term = parse_term(&input)?;
        let source = repository_source_ref(root, &entry)?;
        nodes.push(GraphNode {
            id: NodeId::new(term.id.as_str())?,
            version: term.version,
            kind: NodeKind::SemanticTerm,
            status: NodeStatus::Current,
            source,
            source_hash: source_hash(render_term(&term).as_bytes())?,
            title: term.title,
            statement: term.definition,
        });
    }

    for entry in sorted_markdown_entries(&source_root.join("goals"))? {
        let input = read_to_string(&entry)?;
        let goal = parse_goal(&input)?;
        let source = repository_source_ref(root, &entry)?;
        nodes.push(GraphNode {
            id: NodeId::new(goal.id.as_str())?,
            version: goal.version,
            kind: NodeKind::Goal,
            status: NodeStatus::Current,
            source,
            source_hash: source_hash(render_goal(&goal).as_bytes())?,
            title: goal.title,
            statement: goal.outcome,
        });
    }

    for entry in sorted_markdown_entries(&source_root.join("graph/nodes"))? {
        let source = repository_source_ref(root, &entry)?;
        nodes.push(parse_graph_node(&read_to_string(&entry)?, source)?);
    }

    let mut edges = sorted_markdown_entries(&source_root.join("graph/edges"))?
        .into_iter()
        .map(|entry| {
            let source = repository_source_ref(root, &entry)?;
            parse_graph_edge(&read_to_string(&entry)?, source)
        })
        .collect::<Result<Vec<_>, SourceError>>()?;
    nodes.sort();
    edges.sort();
    Ok(GraphState { nodes, edges })
}

/// Creates the empty authoritative source directories without writing meaning.
pub fn initialize_project(root: &Path) -> Result<(), SourceError> {
    create_dir_all(&root.join(".blueprint/terms"))?;
    create_dir_all(&root.join(".blueprint/goals"))?;
    create_dir_all(&root.join(".blueprint/graph/nodes"))?;
    create_dir_all(&root.join(".blueprint/graph/edges"))?;
    create_dir_all(&root.join(".blueprint/compilations"))?;
    Ok(())
}

/// Writes one goal using canonical rendering and a deterministic filename.
pub fn write_goal(root: &Path, goal: &GoalSource) -> Result<PathBuf, SourceError> {
    let goals_dir = root.join(".blueprint/goals");
    create_dir_all(&goals_dir)?;
    let path = goal_path(root, goal);
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|source| SourceError::Io {
            path: path.clone(),
            source,
        })?;
    file.write_all(render_goal(goal).as_bytes())
        .map_err(|source| SourceError::Io {
            path: path.clone(),
            source,
        })?;
    Ok(path)
}

/// Rewrites one existing goal through its typed identity and canonical renderer.
pub fn replace_goal(root: &Path, goal: &GoalSource) -> Result<PathBuf, SourceError> {
    let goals_dir = root.join(".blueprint/goals");
    create_dir_all(&goals_dir)?;
    let path = goal_path(root, goal);
    fs::write(&path, render_goal(goal)).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Writes one canonical derived goal compilation to a compiler-selected path.
pub fn write_goal_compilation(
    root: &Path,
    goal: &GoalSource,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/compilations");
    create_dir_all(&directory)?;
    let path = directory.join(format!("{}-v{}.json", goal.id.as_str(), goal.version.get()));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Writes one typed M3 outcome-proof contract to its goal-scoped artifact path.
pub fn write_outcome_proof_contract(
    root: &Path,
    contract: &OutcomeProofContract,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/compilations");
    create_dir_all(&directory)?;
    let path = directory.join(format!(
        "{}-v{}-outcome-proof.json",
        contract.goal.id.as_str(),
        contract.goal.version.get()
    ));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Loads one typed M3 outcome-proof contract from its goal-scoped artifact path.
pub fn read_outcome_proof_contract(
    root: &Path,
    goal: &NodeRef,
) -> Result<OutcomeProofContract, SourceError> {
    let path = root.join(".blueprint/compilations").join(format!(
        "{}-v{}-outcome-proof.json",
        goal.id.as_str(),
        goal.version.get()
    ));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "outcome-proof JSON",
        message: error.to_string(),
    })
}

/// Writes one graph-validated ResolutionPacket to its Git-backed canonical path.
pub fn write_resolution_packet(
    root: &Path,
    packet: &ResolutionPacket,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/resolution-packets");
    create_dir_all(&directory)?;
    let path = directory.join(format!("{}.json", packet.question.as_str()));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Loads one Git-backed ResolutionPacket by its exact question identity.
pub fn read_resolution_packet(
    root: &Path,
    question: &QuestionId,
) -> Result<ResolutionPacket, SourceError> {
    let path = root
        .join(".blueprint/resolution-packets")
        .join(format!("{}.json", question.as_str()));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "resolution-packet JSON",
        message: error.to_string(),
    })
}

/// Writes one typed M4 decision kernel to its validated Git-backed path.
pub fn write_decision_kernel(
    root: &Path,
    kernel: &DecisionKernel,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/decisions");
    create_dir_all(&directory)?;
    let path = directory.join(format!("{}.json", kernel.id.as_str()));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Loads one typed M4 decision kernel from its validated Git-backed path.
pub fn read_decision_kernel(
    root: &Path,
    id: &blueprint_domain::DecisionId,
) -> Result<DecisionKernel, SourceError> {
    let path = root
        .join(".blueprint/decisions")
        .join(format!("{}.json", id));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "decision JSON",
        message: error.to_string(),
    })
}

/// Writes one repository index to a commit-scoped Git-backed artifact path.
pub fn write_repository_index(
    root: &Path,
    index: &RepositoryIndex,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/repository");
    create_dir_all(&directory)?;
    let path = directory.join(format!("index-{}.json", index.commit));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Loads one repository index from its commit-scoped artifact path.
pub fn read_repository_index(root: &Path, commit: &str) -> Result<RepositoryIndex, SourceError> {
    let path = root
        .join(".blueprint/repository")
        .join(format!("index-{}.json", commit));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "repository index JSON",
        message: error.to_string(),
    })
}

/// Writes one architecture snapshot to a commit-scoped Git-backed artifact path.
pub fn write_architecture_snapshot(
    root: &Path,
    snapshot: &ArchitectureSnapshot,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/architecture");
    create_dir_all(&directory)?;
    let path = directory.join(format!("snapshot-{}.json", snapshot.commit));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Loads one architecture snapshot from its commit-scoped artifact path.
pub fn read_architecture_snapshot(
    root: &Path,
    commit: &str,
) -> Result<ArchitectureSnapshot, SourceError> {
    let path = root
        .join(".blueprint/architecture")
        .join(format!("snapshot-{}.json", commit));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "architecture snapshot JSON",
        message: error.to_string(),
    })
}

/// Writes one canonical build objective to the Git-backed action projection.
pub fn write_build_objective(
    root: &Path,
    objective: &BuildObjective,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/actions");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!(
        "objective-{}.json",
        objective.objective.id.as_str().replace('.', "-")
    ));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads a Git-backed build objective by exact node identity.
pub fn read_build_objective(
    root: &Path,
    objective_id: &str,
) -> Result<BuildObjective, SourceError> {
    let path = root
        .join(".blueprint/actions")
        .join(format!("objective-{}.json", objective_id.replace('.', "-")));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "build objective JSON",
        message: error.to_string(),
    })
}

/// Writes one immutable action packet to the Git-backed action projection.
pub fn write_action_packet(
    root: &Path,
    packet: &ActionPacket,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/actions");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!(
        "packet-{}.json",
        packet.packet.id.as_str().replace('.', "-")
    ));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads an immutable action packet by exact node identity.
pub fn read_action_packet(root: &Path, packet_id: &str) -> Result<ActionPacket, SourceError> {
    let path = root
        .join(".blueprint/actions")
        .join(format!("packet-{}.json", packet_id.replace('.', "-")));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "action packet JSON",
        message: error.to_string(),
    })
}

/// Serializes a build objective canonically with sorted reference vectors.
pub fn canonical_build_objective_bytes(objective: &BuildObjective) -> Result<Vec<u8>, SourceError> {
    let mut canonical = objective.clone();
    canonical.proof_obligations.sort();
    canonical.decisions.sort();
    canonical.architecture_change.sort();
    canonical.dependency_closure.sort();
    canonical.expected_repository_delta.sort();
    canonical.completion_evidence.sort();
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "build objective JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Serializes an action packet canonically with sorted context vectors.
pub fn canonical_action_packet_bytes(packet: &ActionPacket) -> Result<Vec<u8>, SourceError> {
    let mut canonical = packet.clone();
    canonical.governing_terms.sort();
    canonical.requirements.sort();
    canonical.decisions.sort();
    canonical.affected_architecture.sort();
    canonical.allowed_paths.sort();
    canonical.forbidden_paths.sort();
    canonical.required_interfaces.sort();
    canonical.invariants.sort();
    canonical.non_goals.sort();
    canonical.required_commands.sort();
    canonical.acceptance_tests.sort();
    canonical.known_holes.sort();
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "action packet JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes one immutable execution record to the Git-backed execution projection.
pub fn write_execution_record(
    root: &Path,
    record: &ExecutionRecord,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/executions");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!(
        "{}.json",
        record.execution.id.as_str().replace('.', "-")
    ));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads an execution record by exact execution identity.
pub fn read_execution_record(
    root: &Path,
    execution_id: &str,
) -> Result<ExecutionRecord, SourceError> {
    let path = root
        .join(".blueprint/executions")
        .join(format!("{}.json", execution_id.replace('.', "-")));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "execution record JSON",
        message: error.to_string(),
    })
}

/// Serializes an execution record canonically for deterministic validation.
pub fn canonical_execution_record_bytes(record: &ExecutionRecord) -> Result<Vec<u8>, SourceError> {
    let mut canonical = record.clone();
    canonical.allowed_paths.sort();
    canonical.commands.sort();
    canonical.validations.sort_by(|left, right| {
        (
            &left.validator,
            &left.obligation,
            left.passed,
            &left.evidence,
        )
            .cmp(&(
                &right.validator,
                &right.obligation,
                right.passed,
                &right.evidence,
            ))
    });
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "execution record JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Creates an isolated detached worktree from a known baseline commit.
pub fn prepare_isolated_worktree(
    repository: &Path,
    baseline_commit: &str,
    worktree: &Path,
) -> Result<(), SourceError> {
    if baseline_commit.trim().is_empty() {
        return Err(SourceError::MissingRequired {
            field: "baseline commit",
        });
    }
    let command = format!(
        "git -C {} worktree add --detach {} {}",
        repository.display(),
        worktree.display(),
        baseline_commit
    );
    let output = Command::new("git")
        .arg("-C")
        .arg(repository)
        .arg("worktree")
        .arg("add")
        .arg("--detach")
        .arg(worktree)
        .arg(baseline_commit)
        .output()
        .map_err(|error| SourceError::Command {
            command: command.clone(),
            message: error.to_string(),
        })?;
    if !output.status.success() {
        return Err(SourceError::Command {
            command,
            message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        });
    }
    Ok(())
}

/// Runs one allow-listed, non-shell command inside an isolated worktree.
pub fn run_bounded_command(worktree: &Path, command: &str) -> Result<String, SourceError> {
    let parts = command.split_whitespace().collect::<Vec<_>>();
    let Some(program) = parts.first().copied() else {
        return Err(SourceError::MissingRequired {
            field: "bounded command",
        });
    };
    if !matches!(program, "cargo" | "git" | "rustc" | "rustfmt") {
        return Err(SourceError::Command {
            command: command.to_owned(),
            message: "program is not allow-listed".to_owned(),
        });
    }
    let output = Command::new(program)
        .args(&parts[1..])
        .current_dir(worktree)
        .output()
        .map_err(|error| SourceError::Command {
            command: command.to_owned(),
            message: error.to_string(),
        })?;
    let captured = format!(
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if !output.status.success() {
        return Err(SourceError::Command {
            command: command.to_owned(),
            message: captured,
        });
    }
    Ok(captured)
}

/// Writes authoritative persistent-loop state to Git-backed source.
pub fn write_build_loop_state(root: &Path, bytes: &[u8]) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/loop");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join("state-v1.json");
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads authoritative persistent-loop state from Git-backed source.
pub fn read_build_loop_state(root: &Path) -> Result<BuildLoopState, SourceError> {
    let path = root.join(".blueprint/loop/state-v1.json");
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "persistent loop JSON",
        message: error.to_string(),
    })
}

/// Writes one canonical interruption record under the Git-backed continuation path.
pub fn write_continuation_record(
    root: &Path,
    record: &ContinuationRecord,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/continuations");
    create_dir_all(&directory)?;
    let path = directory.join(format!("{}.json", record.cycle_id));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads one interruption record by its exact cycle identity.
pub fn read_continuation_record(
    root: &Path,
    cycle_id: &str,
) -> Result<ContinuationRecord, SourceError> {
    let path = root
        .join(".blueprint/continuations")
        .join(format!("{cycle_id}.json"));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "continuation JSON",
        message: error.to_string(),
    })
}

/// Serializes persistent-loop state with deterministic objective and execution ordering.
pub fn canonical_build_loop_state_bytes(state: &BuildLoopState) -> Result<Vec<u8>, SourceError> {
    let mut canonical = state.clone();
    canonical
        .objectives
        .sort_by(|left, right| left.objective.cmp(&right.objective));
    canonical
        .executions
        .sort_by(|left, right| left.execution.cmp(&right.execution));
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "persistent loop JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes the canonical read-only M10 workbench projection.
pub fn write_workbench_projection(root: &Path, bytes: &[u8]) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/workbench");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join("projection-v1.json");
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads the Git-backed M10 workbench projection.
pub fn read_workbench_projection(root: &Path) -> Result<WorkbenchProjection, SourceError> {
    let path = root.join(".blueprint/workbench/projection-v1.json");
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "workbench projection JSON",
        message: error.to_string(),
    })
}

/// Serializes a workbench projection using its already validated canonical form.
pub fn canonical_workbench_projection_bytes(
    projection: &WorkbenchProjection,
) -> Result<Vec<u8>, SourceError> {
    let mut bytes = serde_json::to_vec(projection).map_err(|error| SourceError::InvalidToml {
        kind: "workbench projection",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes one deterministic, Git-backed M10 operation result.
pub fn write_workbench_operation_result(
    root: &Path,
    result: &WorkbenchOperationResult,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/workbench/operations");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!("{}.json", result.proposal.operation.id));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads one Git-backed M10 operation result by stable operation ID.
pub fn read_workbench_operation_result(
    root: &Path,
    operation_id: &str,
) -> Result<WorkbenchOperationResult, SourceError> {
    let path = root
        .join(".blueprint/workbench/operations")
        .join(format!("{operation_id}.json"));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "workbench operation JSON",
        message: error.to_string(),
    })
}

/// Reads every retained operation result in canonical filename order.
pub fn read_all_workbench_operation_results(
    root: &Path,
) -> Result<Vec<WorkbenchOperationResult>, SourceError> {
    let directory = root.join(".blueprint/workbench/operations");
    if !directory.exists() {
        return Ok(Vec::new());
    }
    let mut paths = fs::read_dir(&directory)
        .map_err(|source| SourceError::Io {
            path: directory.clone(),
            source,
        })?
        .map(|entry| {
            entry
                .map(|entry| entry.path())
                .map_err(|source| SourceError::Io {
                    path: directory.clone(),
                    source,
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    paths
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let bytes = fs::read(&path).map_err(|source| SourceError::Io {
                path: path.clone(),
                source,
            })?;
            serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
                kind: "workbench operation JSON",
                message: error.to_string(),
            })
        })
        .collect()
}

/// Serializes an operation result with stable JSON and one trailing newline.
pub fn canonical_workbench_operation_result_bytes(
    result: &WorkbenchOperationResult,
) -> Result<Vec<u8>, SourceError> {
    let mut bytes = serde_json::to_vec(result).map_err(|error| SourceError::InvalidToml {
        kind: "workbench operation JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes canonical evidence for an authority-gated application attempt.
pub fn write_workbench_application_evidence(
    root: &Path,
    evidence: &WorkbenchApplicationEvidence,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/workbench/applications");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!("{}.json", evidence.result.proposal.operation.id));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads canonical evidence for one authority-gated application attempt.
pub fn read_workbench_application_evidence(
    root: &Path,
    operation_id: &str,
) -> Result<WorkbenchApplicationEvidence, SourceError> {
    let path = root
        .join(".blueprint/workbench/applications")
        .join(format!("{operation_id}.json"));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "workbench application JSON",
        message: error.to_string(),
    })
}

/// Reads every application-evidence record in canonical filename order.
/// Missing application evidence is represented as an empty collection.
pub fn read_all_workbench_application_evidence(
    root: &Path,
) -> Result<Vec<WorkbenchApplicationEvidence>, SourceError> {
    let directory = root.join(".blueprint/workbench/applications");
    if !directory.exists() {
        return Ok(Vec::new());
    }
    let mut paths = fs::read_dir(&directory)
        .map_err(|source| SourceError::Io {
            path: directory.clone(),
            source,
        })?
        .map(|entry| {
            entry
                .map(|entry| entry.path())
                .map_err(|source| SourceError::Io {
                    path: directory.clone(),
                    source,
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    paths
        .into_iter()
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| {
            let bytes = fs::read(&path).map_err(|source| SourceError::Io {
                path: path.clone(),
                source,
            })?;
            serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
                kind: "workbench application JSON",
                message: error.to_string(),
            })
        })
        .collect()
}

/// Serializes application evidence with one trailing newline.
pub fn canonical_workbench_application_evidence_bytes(
    evidence: &WorkbenchApplicationEvidence,
) -> Result<Vec<u8>, SourceError> {
    let mut bytes = serde_json::to_vec(evidence).map_err(|error| SourceError::InvalidToml {
        kind: "workbench application JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes the Git-authoritative frozen corpus manifest used for differential compilation.
pub fn write_frozen_corpus_manifest(root: &Path, bytes: &[u8]) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/corpus");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join("manifest-v1.json");
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads the Git-authoritative frozen corpus manifest.
pub fn read_frozen_corpus_manifest(root: &Path) -> Result<FrozenCorpusManifest, SourceError> {
    let path = root.join(".blueprint/corpus/manifest-v1.json");
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "frozen corpus JSON",
        message: error.to_string(),
    })
}

/// Serializes the frozen corpus manifest with canonical artifact ordering.
pub fn canonical_frozen_corpus_manifest_bytes(
    manifest: &FrozenCorpusManifest,
) -> Result<Vec<u8>, SourceError> {
    let mut canonical = manifest.clone();
    canonical
        .entries
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "frozen corpus JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes an immutable differential report to the Git-backed evidence projection.
pub fn write_differential_report(
    root: &Path,
    report: &DifferentialReport,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/differential");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!("{}.json", slug(&report.candidate_compiler)));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads a differential report by candidate compiler identity.
pub fn read_differential_report(
    root: &Path,
    candidate_compiler: &str,
) -> Result<DifferentialReport, SourceError> {
    let path = root
        .join(".blueprint/differential")
        .join(format!("{}.json", slug(candidate_compiler)));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "differential report JSON",
        message: error.to_string(),
    })
}

/// Serializes a differential report with deterministic difference ordering.
pub fn canonical_differential_report_bytes(
    report: &DifferentialReport,
) -> Result<Vec<u8>, SourceError> {
    let mut canonical = report.clone();
    canonical
        .differences
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "differential report JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes the version-independent trusted-validator bridge artifact.
pub fn write_trusted_validator_artifact(
    root: &Path,
    _artifact: &TrustedValidatorArtifact,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/self-hosting");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join("validator-v1.json");
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads the trusted-validator bridge artifact.
pub fn read_trusted_validator_artifact(
    root: &Path,
) -> Result<TrustedValidatorArtifact, SourceError> {
    let path = root.join(".blueprint/self-hosting/validator-v1.json");
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "trusted validator JSON",
        message: error.to_string(),
    })
}

/// Serializes the bridge artifact with canonical difference ordering.
pub fn canonical_trusted_validator_artifact_bytes(
    artifact: &TrustedValidatorArtifact,
) -> Result<Vec<u8>, SourceError> {
    let mut canonical = artifact.clone();
    canonical
        .differences
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "trusted validator JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes an immutable self-hosting review to Git-backed promotion evidence.
pub fn write_self_hosting_review(
    root: &Path,
    review: &SelfHostingReview,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/self-hosting");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!("{}.json", slug(&review.candidate_compiler)));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads a self-hosting review by candidate compiler identity.
pub fn read_self_hosting_review(
    root: &Path,
    candidate_compiler: &str,
) -> Result<SelfHostingReview, SourceError> {
    let path = root
        .join(".blueprint/self-hosting")
        .join(format!("{}.json", slug(candidate_compiler)));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "self-hosting review JSON",
        message: error.to_string(),
    })
}

/// Serializes self-hosting review evidence with canonical list ordering.
pub fn canonical_self_hosting_review_bytes(
    review: &SelfHostingReview,
) -> Result<Vec<u8>, SourceError> {
    let mut canonical = review.clone();
    canonical.protected_subsystems.sort();
    canonical
        .differential
        .differences
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "self-hosting review JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes a canonical self-hosting promotion lifecycle record to Git-backed
/// evidence. The engine performs transitions; this layer only persists bytes.
pub fn write_self_hosting_promotion(
    root: &Path,
    promotion: &SelfHostingPromotion,
    bytes: &[u8],
) -> Result<PathBuf, SourceError> {
    let directory = root.join(".blueprint/self-hosting/promotions");
    fs::create_dir_all(&directory).map_err(|source| SourceError::Io {
        path: directory.clone(),
        source,
    })?;
    let path = directory.join(format!("{}.json", slug(&promotion.candidate_commit)));
    fs::write(&path, bytes).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    Ok(path)
}

/// Reads a self-hosting promotion lifecycle record by candidate commit.
pub fn read_self_hosting_promotion(
    root: &Path,
    candidate_commit: &str,
) -> Result<SelfHostingPromotion, SourceError> {
    let path = root
        .join(".blueprint/self-hosting/promotions")
        .join(format!("{}.json", slug(candidate_commit)));
    let bytes = fs::read(&path).map_err(|source| SourceError::Io {
        path: path.clone(),
        source,
    })?;
    serde_json::from_slice(&bytes).map_err(|error| SourceError::InvalidToml {
        kind: "self-hosting promotion JSON",
        message: error.to_string(),
    })
}

/// Serializes promotion evidence with canonical nested review ordering.
pub fn canonical_self_hosting_promotion_bytes(
    promotion: &SelfHostingPromotion,
) -> Result<Vec<u8>, SourceError> {
    let mut canonical = promotion.clone();
    canonical.review.protected_subsystems.sort();
    canonical
        .review
        .differential
        .differences
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let mut bytes = serde_json::to_vec(&canonical).map_err(|error| SourceError::InvalidToml {
        kind: "self-hosting promotion JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Extracts the deterministic, file-authoritative index of a Rust repository.
pub fn load_repository_index(root: &Path, commit: &str) -> Result<RepositoryIndex, SourceError> {
    let commit = commit.trim();
    if commit.is_empty() {
        return Err(SourceError::MissingRequired { field: "commit" });
    }
    let cargo_path = root.join("Cargo.toml");
    let cargo_text = read_to_string(&cargo_path)?;
    let cargo: toml::Value =
        toml::from_str(&cargo_text).map_err(|error| SourceError::InvalidToml {
            kind: "Cargo",
            message: error.to_string(),
        })?;
    let mut facts = Vec::new();
    let mut members = Vec::new();
    if let Some(values) = cargo
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array)
    {
        for member in values.iter().filter_map(toml::Value::as_str) {
            let member = member.to_owned();
            members.push(member.clone());
            facts.push(repository_fact(
                RepositoryFactKind::WorkspaceMember,
                None,
                member.clone(),
                format!("Cargo workspace member `{member}`."),
                commit,
            ));
            facts.push(repository_fact(
                RepositoryFactKind::OwnershipBoundary,
                Some(member.clone()),
                member.clone(),
                "Workspace membership defines an ownership boundary.".to_owned(),
                commit,
            ));
        }
    }
    collect_cargo_table(
        &cargo,
        "dependencies",
        RepositoryFactKind::Dependency,
        &mut facts,
        commit,
    );
    collect_cargo_table(
        &cargo,
        "dev-dependencies",
        RepositoryFactKind::Dependency,
        &mut facts,
        commit,
    );
    if let Some(workspace_dependencies) = cargo
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
    {
        collect_cargo_value_table(
            workspace_dependencies,
            "workspace.dependencies",
            RepositoryFactKind::Dependency,
            &mut facts,
            commit,
        );
    }
    if let Some(features) = cargo.get("features").and_then(toml::Value::as_table) {
        for feature in features.keys() {
            facts.push(repository_fact(
                RepositoryFactKind::Feature,
                Some("Cargo.toml".to_owned()),
                feature.clone(),
                format!("Cargo feature `{feature}`."),
                commit,
            ));
        }
    }
    facts.push(repository_fact(
        RepositoryFactKind::Configuration,
        Some("Cargo.toml".to_owned()),
        "Cargo.toml".to_owned(),
        "Rust workspace manifest.".to_owned(),
        commit,
    ));
    facts.push(repository_fact(
        RepositoryFactKind::Commit,
        None,
        commit.to_owned(),
        format!("Repository observations are bound to commit `{commit}`."),
        commit,
    ));

    let mut files = Vec::new();
    collect_repository_files(root, root, &mut files)?;
    for path in files {
        let relative = path
            .strip_prefix(root)
            .map_err(|_| SourceError::SourceOutsideRoot {
                path: path.clone(),
                root: root.to_owned(),
            })?;
        let relative = relative
            .to_str()
            .ok_or_else(|| SourceError::NonUtf8Source(relative.to_owned()))?
            .replace(std::path::MAIN_SEPARATOR, "/");
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default();
        if extension == "rs" {
            facts.push(repository_fact(
                RepositoryFactKind::Module,
                Some(relative.clone()),
                relative.clone(),
                "Rust source module.".to_owned(),
                commit,
            ));
            let source = read_to_string(&path)?;
            for line in source.lines() {
                let trimmed = line.trim();
                if trimmed.starts_with("use ") || trimmed.starts_with("pub use ") {
                    facts.push(repository_fact(
                        RepositoryFactKind::Import,
                        Some(relative.clone()),
                        trimmed.to_owned(),
                        "Rust import observed in source.".to_owned(),
                        commit,
                    ));
                }
                if [
                    "pub fn ",
                    "pub struct ",
                    "pub enum ",
                    "pub trait ",
                    "pub type ",
                    "fn ",
                    "struct ",
                    "enum ",
                    "trait ",
                ]
                .iter()
                .any(|prefix| trimmed.starts_with(prefix))
                {
                    facts.push(repository_fact(
                        RepositoryFactKind::Symbol,
                        Some(relative.clone()),
                        trimmed.to_owned(),
                        "Rust symbol observed in source.".to_owned(),
                        commit,
                    ));
                }
                if trimmed.contains("#[test]") {
                    facts.push(repository_fact(
                        RepositoryFactKind::Test,
                        Some(relative.clone()),
                        trimmed.to_owned(),
                        "Rust test annotation observed in source.".to_owned(),
                        commit,
                    ));
                }
            }
            if relative.ends_with("/src/main.rs")
                || relative == "src/main.rs"
                || relative.contains("/src/bin/")
            {
                facts.push(repository_fact(
                    RepositoryFactKind::Binary,
                    Some(relative.clone()),
                    relative.clone(),
                    "Rust binary source.".to_owned(),
                    commit,
                ));
            }
            if relative.contains("/tests/") || relative.starts_with("tests/") {
                facts.push(repository_fact(
                    RepositoryFactKind::Test,
                    Some(relative.clone()),
                    relative.clone(),
                    "Rust integration-test source.".to_owned(),
                    commit,
                ));
            }
        }
        if ["toml", "json", "yaml", "yml"].contains(&extension) {
            facts.push(repository_fact(
                RepositoryFactKind::Configuration,
                Some(relative.clone()),
                relative.clone(),
                "Repository configuration file.".to_owned(),
                commit,
            ));
        }
        if relative.contains("/migrations/") || relative.starts_with("migrations/") {
            facts.push(repository_fact(
                RepositoryFactKind::Migration,
                Some(relative.clone()),
                relative.clone(),
                "Repository migration file.".to_owned(),
                commit,
            ));
        }
        if relative.contains("schema") || extension == "sql" {
            facts.push(repository_fact(
                RepositoryFactKind::Schema,
                Some(relative.clone()),
                relative.clone(),
                "Repository API or persistence schema file.".to_owned(),
                commit,
            ));
        }
    }
    facts.sort_by(|left, right| {
        (&left.kind, &left.path, &left.subject, &left.statement).cmp(&(
            &right.kind,
            &right.path,
            &right.subject,
            &right.statement,
        ))
    });
    facts.dedup();
    let mut index = RepositoryIndex {
        schema_version: 1,
        commit: commit.to_owned(),
        facts,
        artifact_hash: String::new(),
    };
    index.artifact_hash = repository_index_hash(&index)?;
    Ok(index)
}

/// Serializes a repository index in canonical JSON form.
pub fn canonical_repository_index_bytes(index: &RepositoryIndex) -> Result<Vec<u8>, SourceError> {
    let mut payload = index.clone();
    payload.artifact_hash.clear();
    let mut bytes = serde_json::to_vec(&payload).map_err(|error| SourceError::InvalidToml {
        kind: "repository index JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Derives a deterministic architecture projection from observed repository facts.
pub fn architecture_snapshot(index: &RepositoryIndex) -> Result<ArchitectureSnapshot, SourceError> {
    let mut nodes = Vec::new();
    for fact in &index.facts {
        let kind = match fact.kind {
            RepositoryFactKind::WorkspaceMember => ArchitectureKind::Component,
            RepositoryFactKind::Module => ArchitectureKind::Module,
            RepositoryFactKind::Test => ArchitectureKind::TestBoundary,
            _ => continue,
        };
        let node_id = NodeId::new(format!(
            "blueprint.architecture.{}",
            slug(&format!("{:?}-{}", kind, fact.subject))
        ))
        .map_err(SourceError::from)?;
        nodes.push(ArchitectureNode {
            node: NodeRef {
                id: node_id,
                version: TermVersion::new(1).map_err(|_| SourceError::MissingRequired {
                    field: "architecture node version",
                })?,
            },
            kind,
            name: fact.subject.clone(),
            source: fact.path.clone(),
            provenance: DerivationProvenance::Deterministic,
        });
    }
    nodes.sort_by(|left, right| left.node.cmp(&right.node));
    nodes.dedup_by(|left, right| left.node == right.node);
    let mut relationships = Vec::new();
    for component in nodes
        .iter()
        .filter(|node| node.kind == ArchitectureKind::Component)
    {
        for module in nodes
            .iter()
            .filter(|node| node.kind == ArchitectureKind::Module)
        {
            if module
                .source
                .as_deref()
                .is_some_and(|source| source.starts_with(&component.name))
            {
                relationships.push(ArchitectureRelationship {
                    from: component.node.clone(),
                    to: module.node.clone(),
                    relationship: "OWNS".to_owned(),
                    provenance: DerivationProvenance::Deterministic,
                });
            }
        }
    }
    relationships.sort_by(|left, right| {
        (&left.from, &left.to, &left.relationship).cmp(&(
            &right.from,
            &right.to,
            &right.relationship,
        ))
    });
    let mut snapshot = ArchitectureSnapshot {
        schema_version: 1,
        commit: index.commit.clone(),
        nodes,
        relationships,
        artifact_hash: String::new(),
    };
    snapshot.artifact_hash = architecture_snapshot_hash(&snapshot)?;
    Ok(snapshot)
}

/// Serializes an architecture snapshot in canonical JSON form.
pub fn canonical_architecture_snapshot_bytes(
    snapshot: &ArchitectureSnapshot,
) -> Result<Vec<u8>, SourceError> {
    let mut payload = snapshot.clone();
    payload.artifact_hash.clear();
    let mut bytes = serde_json::to_vec(&payload).map_err(|error| SourceError::InvalidToml {
        kind: "architecture snapshot JSON",
        message: error.to_string(),
    })?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Calculates an explainable repository impact cone from observed facts.
pub fn repository_change_cone(
    index: &RepositoryIndex,
    changed_paths: &[String],
    forbidden_patterns: &[String],
) -> RepositoryChangeCone {
    let mut changed = changed_paths
        .iter()
        .map(|path| path.trim_matches('/').to_owned())
        .filter(|path| !path.is_empty())
        .collect::<Vec<_>>();
    changed.sort();
    changed.dedup();
    let affects = |path: &str| {
        changed.iter().any(|root| {
            path == root
                || path.starts_with(&format!("{root}/"))
                || root.starts_with(&format!("{path}/"))
        })
    };
    let affected_modules = index
        .facts
        .iter()
        .filter(|fact| fact.kind == RepositoryFactKind::Module)
        .filter_map(|fact| fact.path.as_ref())
        .filter(|path| affects(path))
        .cloned()
        .collect::<Vec<_>>();
    let affected_stems = affected_modules
        .iter()
        .filter_map(|path| Path::new(path).file_stem().and_then(|stem| stem.to_str()))
        .collect::<Vec<_>>();
    let affected_interfaces = index
        .facts
        .iter()
        .filter(|fact| fact.kind == RepositoryFactKind::Symbol)
        .filter(|fact| fact.path.as_deref().is_some_and(affects))
        .map(|fact| fact.subject.clone())
        .filter(|subject| subject.starts_with("pub "))
        .collect::<Vec<_>>();
    let required_tests = index
        .facts
        .iter()
        .filter(|fact| fact.kind == RepositoryFactKind::Test)
        .filter(|fact| {
            fact.path.as_deref().is_some_and(|path| {
                affects(path) || affected_stems.iter().any(|stem| path.contains(stem))
            })
        })
        .map(|fact| fact.path.clone().unwrap_or_else(|| fact.subject.clone()))
        .collect::<Vec<_>>();
    let likely_migrations = index
        .facts
        .iter()
        .filter(|fact| fact.kind == RepositoryFactKind::Migration)
        .filter_map(|fact| fact.path.clone())
        .collect::<Vec<_>>();
    let forbidden_paths = index
        .facts
        .iter()
        .filter_map(|fact| fact.path.clone())
        .filter(|path| {
            forbidden_patterns
                .iter()
                .any(|pattern| path.contains(pattern))
        })
        .collect::<Vec<_>>();
    let affected_components = index
        .facts
        .iter()
        .filter(|fact| fact.kind == RepositoryFactKind::WorkspaceMember)
        .filter(|fact| affects(&fact.subject))
        .map(|fact| fact.subject.clone())
        .collect::<Vec<_>>();
    let unaffected_components = index
        .facts
        .iter()
        .filter(|fact| fact.kind == RepositoryFactKind::WorkspaceMember)
        .map(|fact| fact.subject.clone())
        .filter(|component| !affected_components.contains(component))
        .collect::<Vec<_>>();
    let mut parallel_conflicts = Vec::new();
    for (index, left) in changed.iter().enumerate() {
        for right in changed.iter().skip(index + 1) {
            if left.starts_with(&format!("{right}/")) || right.starts_with(&format!("{left}/")) {
                parallel_conflicts.push(format!("overlapping change roots: `{left}` and `{right}"));
            }
        }
    }
    RepositoryChangeCone {
        commit: index.commit.clone(),
        changed_paths: changed,
        affected_modules,
        affected_interfaces,
        required_tests,
        likely_migrations,
        forbidden_paths,
        unaffected_components,
        parallel_conflicts,
    }
}

fn repository_fact(
    kind: RepositoryFactKind,
    path: Option<String>,
    subject: String,
    statement: String,
    commit: &str,
) -> RepositoryFact {
    RepositoryFact {
        kind,
        path,
        subject,
        statement,
        commit: commit.to_owned(),
        provenance: DerivationProvenance::Deterministic,
    }
}

fn collect_cargo_table(
    cargo: &toml::Value,
    name: &str,
    kind: RepositoryFactKind,
    facts: &mut Vec<RepositoryFact>,
    commit: &str,
) {
    if let Some(table) = cargo.get(name).and_then(toml::Value::as_table) {
        collect_cargo_value_table(
            &toml::Value::Table(table.clone()),
            name,
            kind,
            facts,
            commit,
        );
    }
}

fn collect_cargo_value_table(
    value: &toml::Value,
    name: &str,
    kind: RepositoryFactKind,
    facts: &mut Vec<RepositoryFact>,
    commit: &str,
) {
    if let Some(table) = value.as_table() {
        for dependency in table.keys() {
            facts.push(repository_fact(
                kind,
                Some("Cargo.toml".to_owned()),
                dependency.clone(),
                format!("Cargo {name} entry `{dependency}`."),
                commit,
            ));
        }
    }
}

fn collect_repository_files(
    root: &Path,
    current: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), SourceError> {
    for entry in fs::read_dir(current).map_err(|source| SourceError::Io {
        path: current.to_owned(),
        source,
    })? {
        let entry = entry.map_err(|source| SourceError::Io {
            path: current.to_owned(),
            source,
        })?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if [".git", "target", ".blueprint"].contains(&name.as_str()) {
                continue;
            }
            collect_repository_files(root, &path, files)?;
        } else if path.is_file() && path.strip_prefix(root).is_ok() {
            files.push(path);
        }
    }
    files.sort();
    Ok(())
}

fn slug(value: &str) -> String {
    let mut output = String::new();
    for character in value.to_ascii_lowercase().chars() {
        if character.is_ascii_alphanumeric() {
            output.push(character);
        } else if !output.ends_with('-') {
            output.push('-');
        }
    }
    output.trim_matches('-').to_owned()
}

fn repository_index_hash(index: &RepositoryIndex) -> Result<String, SourceError> {
    let mut payload = index.clone();
    payload.artifact_hash.clear();
    let bytes = serde_json::to_vec(&payload).map_err(|error| SourceError::InvalidToml {
        kind: "repository index JSON",
        message: error.to_string(),
    })?;
    Ok(hex_digest(&Sha256::digest(bytes)))
}

fn architecture_snapshot_hash(snapshot: &ArchitectureSnapshot) -> Result<String, SourceError> {
    let mut payload = snapshot.clone();
    payload.artifact_hash.clear();
    let bytes = serde_json::to_vec(&payload).map_err(|error| SourceError::InvalidToml {
        kind: "architecture snapshot JSON",
        message: error.to_string(),
    })?;
    Ok(hex_digest(&Sha256::digest(bytes)))
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

fn goal_path(root: &Path, goal: &GoalSource) -> PathBuf {
    root.join(".blueprint/goals")
        .join(format!("{}-v{}.md", goal.id.as_str(), goal.version.get()))
}

fn split_envelope(input: &str) -> Result<(String, String), SourceError> {
    let normalized = input.replace("\r\n", "\n");
    let remainder = normalized
        .strip_prefix("+++\n")
        .ok_or(SourceError::InvalidEnvelope)?;
    let (front_matter, body) = remainder
        .split_once("\n+++\n")
        .ok_or(SourceError::InvalidEnvelope)?;
    Ok((front_matter.to_owned(), body.to_owned()))
}

fn parse_term_body(body: &str) -> Result<ParsedTermBody, SourceError> {
    let normalized = body.trim();
    let mut lines = normalized.lines().peekable();
    let title = parse_title(lines.next())?;
    while lines.peek().is_some_and(|line| line.trim().is_empty()) {
        lines.next();
    }

    let mut definition_lines = Vec::new();
    while let Some(line) = lines.peek() {
        if line.starts_with("## ") {
            break;
        }
        definition_lines.push((*line).to_owned());
        lines.next();
    }
    let definition = required_text(definition_lines.join("\n"), "definition")?;
    let mut sections = BTreeMap::new();
    while let Some(heading) = lines.next() {
        if heading.trim().is_empty() {
            continue;
        }
        let name = heading
            .strip_prefix("## ")
            .ok_or_else(|| SourceError::UnsupportedSection(heading.to_owned()))?;
        if !matches!(
            name,
            "Exclusions" | "Implications" | "Examples" | "Counterexamples"
        ) {
            return Err(SourceError::UnsupportedSection(name.to_owned()));
        }
        let mut values = Vec::new();
        while let Some(line) = lines.peek() {
            if line.starts_with("## ") {
                break;
            }
            let line = (*line).trim();
            lines.next();
            if line.is_empty() {
                continue;
            }
            let value = line
                .strip_prefix("- ")
                .ok_or_else(|| SourceError::InvalidSectionBody {
                    section: name.to_owned(),
                })?;
            values.push(value.to_owned());
        }
        if sections.insert(name.to_owned(), values).is_some() {
            return Err(SourceError::UnsupportedSection(format!("duplicate {name}")));
        }
    }
    Ok(ParsedTermBody {
        title,
        definition,
        sections,
    })
}

fn parse_goal_body(body: &str) -> Result<(String, String), SourceError> {
    parse_record_body(body, "outcome")
}

fn parse_record_body(
    body: &str,
    statement_field: &'static str,
) -> Result<(String, String), SourceError> {
    let normalized = body.trim();
    let mut lines = normalized.lines();
    let title = parse_title(lines.next())?;
    let statement_lines = lines
        .skip_while(|line| line.trim().is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if statement_lines.iter().any(|line| line.starts_with("## ")) {
        return Err(SourceError::UnsupportedSection(format!(
            "{statement_field} body"
        )));
    }
    let statement = required_text(statement_lines.join("\n"), statement_field)?;
    Ok((title, statement))
}

fn parse_title(line: Option<&str>) -> Result<String, SourceError> {
    let title = line
        .and_then(|value| value.strip_prefix("# "))
        .ok_or(SourceError::MissingRequired { field: "title" })?;
    required_text(title.to_owned(), "title")
}

fn required_section(
    sections: &BTreeMap<String, Vec<String>>,
    name: &'static str,
) -> Result<Vec<String>, SourceError> {
    sections
        .get(name)
        .cloned()
        .ok_or(SourceError::MissingRequired { field: name })
}

fn required_text(value: String, field: &'static str) -> Result<String, SourceError> {
    let value = value.trim().to_owned();
    if value.is_empty() {
        return Err(SourceError::MissingRequired { field });
    }
    Ok(value)
}

fn normalize_list(values: Vec<String>, field: &'static str) -> Result<Vec<String>, SourceError> {
    if values.is_empty() {
        return Err(SourceError::MissingRequired { field });
    }
    normalize_optional_list(values).and_then(|values| {
        if values.is_empty() {
            Err(SourceError::MissingRequired { field })
        } else {
            Ok(values)
        }
    })
}

fn normalize_optional_list(values: Vec<String>) -> Result<Vec<String>, SourceError> {
    values
        .into_iter()
        .map(|value| required_text(value, "list item"))
        .collect()
}

fn sorted_markdown_entries(path: &Path) -> Result<Vec<PathBuf>, SourceError> {
    let entries = fs::read_dir(path).map_err(|source| SourceError::Io {
        path: path.to_owned(),
        source,
    })?;
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|source| SourceError::Io {
            path: path.to_owned(),
            source,
        })?;
        let entry_path = entry.path();
        if !entry_path.is_file()
            || entry_path.extension().and_then(|value| value.to_str()) != Some("md")
        {
            return Err(SourceError::UnsupportedEntry(entry_path));
        }
        paths.push(entry_path);
    }
    paths.sort();
    Ok(paths)
}

fn read_to_string(path: &Path) -> Result<String, SourceError> {
    fs::read_to_string(path).map_err(|source| SourceError::Io {
        path: path.to_owned(),
        source,
    })
}

fn create_dir_all(path: &Path) -> Result<(), SourceError> {
    fs::create_dir_all(path).map_err(|source| SourceError::Io {
        path: path.to_owned(),
        source,
    })
}

fn repository_source_ref(root: &Path, path: &Path) -> Result<SourceRef, SourceError> {
    let relative = path
        .strip_prefix(root)
        .map_err(|_| SourceError::SourceOutsideRoot {
            path: path.to_owned(),
            root: root.to_owned(),
        })?;
    let text = relative
        .to_str()
        .ok_or_else(|| SourceError::NonUtf8Source(relative.to_owned()))?
        .replace(std::path::MAIN_SEPARATOR, "/");
    SourceRef::new(text).map_err(SourceError::from)
}

fn source_hash(bytes: &[u8]) -> Result<SourceHash, SourceError> {
    let digest = Sha256::digest(bytes);
    let mut output = String::with_capacity(digest.len() * 2);
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for byte in digest {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    SourceHash::new(output).map_err(SourceError::from)
}

fn toml_string(value: &str) -> String {
    toml::Value::String(value.to_owned()).to_string()
}

fn render_string_array(values: &[String]) -> String {
    let values = values
        .iter()
        .map(|value| toml_string(value))
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{values}]")
}

fn render_section(output: &mut String, title: &str, values: &[String]) {
    output.push_str("\n\n## ");
    output.push_str(title);
    output.push_str("\n\n");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            output.push('\n');
        }
        output.push_str("- ");
        output.push_str(value.trim());
    }
}

const fn term_status(status: TermStatus) -> &'static str {
    match status {
        TermStatus::Draft => "draft",
        TermStatus::Locked => "locked",
    }
}

const fn goal_status(status: GoalStatus) -> &'static str {
    match status {
        GoalStatus::Draft => "draft",
    }
}

const fn node_kind(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::SemanticTerm => "semantic_term",
        NodeKind::Goal => "goal",
        NodeKind::Observation => "observation",
        NodeKind::Outcome => "outcome",
        NodeKind::ProofObligation => "proof_obligation",
        NodeKind::Requirement => "requirement",
        NodeKind::Decision => "decision",
        NodeKind::DecisionAlternative => "decision_alternative",
        NodeKind::ArchitectureComponent => "architecture_component",
        NodeKind::Interface => "interface",
        NodeKind::Invariant => "invariant",
        NodeKind::Evaluation => "evaluation",
        NodeKind::BuildObjective => "build_objective",
        NodeKind::ActionPacket => "action_packet",
        NodeKind::Execution => "execution",
        NodeKind::RuntimeEvidence => "runtime_evidence",
    }
}

const fn node_status(status: NodeStatus) -> &'static str {
    match status {
        NodeStatus::Current => "current",
        NodeStatus::Stale => "stale",
    }
}

const fn relationship(value: Relationship) -> &'static str {
    match value {
        Relationship::Governs => "GOVERNS",
        Relationship::Requires => "REQUIRES",
        Relationship::Enables => "ENABLES",
        Relationship::Constrains => "CONSTRAINS",
        Relationship::ConflictsWith => "CONFLICTS_WITH",
        Relationship::Supports => "SUPPORTS",
        Relationship::Contradicts => "CONTRADICTS",
        Relationship::Tests => "TESTS",
        Relationship::Implements => "IMPLEMENTS",
        Relationship::Realizes => "REALIZES",
        Relationship::Invalidates => "INVALIDATES",
        Relationship::Supersedes => "SUPERSEDES",
        Relationship::Produces => "PRODUCES",
    }
}

const fn invalidation_direction(value: InvalidationDirection) -> &'static str {
    match value {
        InvalidationDirection::FromTo => "from_to",
        InvalidationDirection::ToFrom => "to_from",
        InvalidationDirection::None => "none",
    }
}

#[cfg(test)]
mod tests {
    use super::{
        architecture_snapshot, canonical_action_packet_bytes,
        canonical_architecture_snapshot_bytes, canonical_build_loop_state_bytes,
        canonical_build_objective_bytes, canonical_differential_report_bytes,
        canonical_execution_record_bytes, canonical_frozen_corpus_manifest_bytes,
        canonical_repository_index_bytes, canonical_self_hosting_promotion_bytes,
        canonical_self_hosting_review_bytes, canonical_trusted_validator_artifact_bytes,
        canonical_workbench_application_evidence_bytes, canonical_workbench_operation_result_bytes,
        canonical_workbench_projection_bytes, load_repository_index, parse_goal, parse_graph_edge,
        parse_graph_node, parse_term, read_action_packet, read_all_workbench_application_evidence,
        read_all_workbench_operation_results, read_architecture_snapshot, read_build_loop_state,
        read_build_objective, read_continuation_record, read_decision_kernel,
        read_differential_report, read_execution_record, read_frozen_corpus_manifest,
        read_outcome_proof_contract, read_repository_index, read_resolution_packet,
        read_self_hosting_promotion, read_self_hosting_review, read_trusted_validator_artifact,
        read_workbench_application_evidence, read_workbench_operation_result,
        read_workbench_projection, render_goal, render_graph_edge, render_graph_node, render_term,
        repository_change_cone, run_bounded_command, write_action_packet,
        write_architecture_snapshot, write_build_loop_state, write_build_objective,
        write_continuation_record, write_decision_kernel, write_differential_report,
        write_execution_record, write_frozen_corpus_manifest, write_outcome_proof_contract,
        write_repository_index, write_resolution_packet, write_self_hosting_promotion,
        write_self_hosting_review, write_trusted_validator_artifact,
        write_workbench_application_evidence, write_workbench_operation_result,
        write_workbench_projection,
    };
    use blueprint_domain::{
        ActionPacket, ArchitectureKind, BuildLoopState, BuildObjective, ContinuationRecord,
        ContinuationStatus, CorpusEntry, DifferentialDifference, DifferentialReport,
        ExecutionRecord, ExecutionStatus, FrozenCorpusManifest, LoopDecision, NodeId, NodeRef,
        ObjectiveStatus, OutcomeProofContract, PromotionDisposition, PromotionStatus, QuestionId,
        RepositoryFactKind, ResolutionAuthority, ResolutionBudget, ResolutionDisposition,
        ResolutionHumanAction, ResolutionPacket, ResolutionQuestionClass, Reversibility,
        SelfHostingPromotion, SelfHostingReview, SourceRef, TermId, TermRef, TermVersion,
        TrustedValidatorArtifact, ValidationResult, WorkbenchApplicationEvidence,
        WorkbenchMutation, WorkbenchMutationProposal, WorkbenchOperationDisposition,
        WorkbenchOperationResult, WorkbenchProjection,
    };

    const TERM: &str = r#"+++
id = "language.semantic-term"
version = 1
status = "locked"
scope = ["codex-execution", "blueprint-compiler"]
+++

# Semantic term

A phrase with reusable meaning.

## Exclusions

- Unresolved language.

## Implications

- Uses stay within scope.
"#;

    const GOAL: &str = r#"+++
id = "blueprint.goal.demo"
version = 1
status = "draft"
governing_terms = [{ id = "language.semantic-term", version = 1 }]
decision_phrases = [{ phrase = "reusable meaning", blocking = true, term_id = "language.semantic-term", term_version = 1 }]
+++

# Demo outcome

The repository compiles a goal.
"#;

    const GRAPH_NODE: &str = r#"+++
id = "blueprint.requirement.demo"
version = 1
kind = "requirement"
status = "current"
+++

# Demo requirement

The graph is explicit.
"#;

    const GRAPH_EDGE: &str = r#"+++
id = "blueprint.edge.demo"
relationship = "TESTS"
from_id = "blueprint.evaluation.demo"
from_version = 1
to_id = "blueprint.requirement.demo"
to_version = 1
invalidation = "none"
+++

The evaluation explicitly tests the requirement.
"#;

    #[test]
    fn valid_term_parses_and_canonical_rendering_is_stable()
    -> Result<(), Box<dyn std::error::Error>> {
        let term = parse_term(TERM)?;
        let first = render_term(&term);
        let second = render_term(&parse_term(&first)?);
        assert_eq!(first, second);
        assert_eq!(term, parse_term(TERM)?);
        Ok(())
    }

    #[test]
    fn missing_exclusions_fail() {
        let source = TERM.replace("## Exclusions\n\n- Unresolved language.\n\n", "");
        assert!(parse_term(&source).is_err());
    }

    #[test]
    fn goal_round_trip_is_stable() -> Result<(), Box<dyn std::error::Error>> {
        let goal = parse_goal(GOAL)?;
        let first = render_goal(&goal);
        let second = render_goal(&parse_goal(&first)?);
        assert_eq!(first, second);
        Ok(())
    }

    #[test]
    fn graph_records_round_trip_and_node_hash_binds_canonical_source()
    -> Result<(), Box<dyn std::error::Error>> {
        let node_source = SourceRef::new(".blueprint/graph/nodes/demo.md")?;
        let node = parse_graph_node(GRAPH_NODE, node_source.clone())?;
        let rendered_node = render_graph_node(&node);
        let reparsed_node = parse_graph_node(&rendered_node, node_source)?;
        assert_eq!(node, reparsed_node);

        let edge_source = SourceRef::new(".blueprint/graph/edges/demo.md")?;
        let edge = parse_graph_edge(GRAPH_EDGE, edge_source.clone())?;
        let rendered_edge = render_graph_edge(&edge);
        assert_eq!(edge, parse_graph_edge(&rendered_edge, edge_source)?);
        Ok(())
    }

    #[test]
    fn outcome_proof_contract_round_trips_through_git_backed_compilation_path()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let contract = OutcomeProofContract {
            schema_version: 1,
            compiler_version: "0.4.0".to_owned(),
            goal: NodeRef {
                id: NodeId::new("blueprint.goal.demo")?,
                version: TermVersion::new(1)?,
            },
            governing_terms: Vec::new(),
            records: Vec::new(),
            relationships: Vec::new(),
            unresolved: vec!["candidate remains unresolved".to_owned()],
            artifact_hash: "a".repeat(64),
        };
        let bytes = serde_json::to_vec(&contract)?;
        let path = write_outcome_proof_contract(root.path(), &contract, &bytes)?;
        assert!(path.ends_with("blueprint.goal.demo-v1-outcome-proof.json"));
        assert_eq!(
            contract,
            read_outcome_proof_contract(root.path(), &contract.goal)?
        );
        Ok(())
    }

    #[test]
    fn resolution_packet_round_trips_through_git_backed_packet_path()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let question = QuestionId::new("blueprint.question.packet")?;
        let packet = ResolutionPacket {
            question: question.clone(),
            why_it_matters: "Protects a bounded compiler decision.".to_owned(),
            affected_dependency_cone: Vec::new(),
            dependency_root: NodeRef {
                id: NodeId::new("blueprint.node.root")?,
                version: TermVersion::new(1)?,
            },
            question_class: ResolutionQuestionClass::Technical,
            required_authority: ResolutionAuthority::Evidence,
            evidence_sought: vec!["fixture".to_owned()],
            evidence_obtained: vec!["fixture result".to_owned()],
            candidate_resolutions: vec!["retain packet".to_owned()],
            counterexamples: Vec::new(),
            consequences: Vec::new(),
            unresolved_uncertainty: Vec::new(),
            budget: ResolutionBudget {
                max_tokens: 10,
                max_wall_clock_seconds: 10,
                max_tool_calls: 1,
                max_external_cost_minor: 0,
            },
            compute_consumed: ResolutionBudget {
                max_tokens: 1,
                max_wall_clock_seconds: 1,
                max_tool_calls: 0,
                max_external_cost_minor: 0,
            },
            recommended_resolution: Some("retain packet".to_owned()),
            disposition: ResolutionDisposition::Recommended,
            stopped_dimensions: Vec::new(),
            escalation_requirement: None,
            requested_human_action: ResolutionHumanAction::Confirm,
        };
        let bytes = serde_json::to_vec(&packet)?;
        let path = write_resolution_packet(root.path(), &packet, &bytes)?;
        assert!(path.ends_with("blueprint.question.packet.json"));
        assert_eq!(packet, read_resolution_packet(root.path(), &question)?);
        Ok(())
    }

    #[test]
    fn continuation_record_round_trips_through_git_backed_interruption_path()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let record = ContinuationRecord {
            cycle_id: "cycle.1".to_owned(),
            pre_state_hash: "a".repeat(64),
            decision: LoopDecision::Stop {
                reason: blueprint_domain::LoopStopReason::NoReadyObjective,
            },
            status: ContinuationStatus::Pending,
        };
        let bytes = serde_json::to_vec(&record)?;
        let path = write_continuation_record(root.path(), &record, &bytes)?;
        assert!(path.ends_with("cycle.1.json"));
        assert_eq!(record, read_continuation_record(root.path(), "cycle.1")?);
        Ok(())
    }

    #[test]
    fn decision_kernel_round_trips_through_git_backed_decision_path()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let kernel = blueprint_engine::compile_chair_rental_decision()?;
        let bytes = serde_json::to_vec(&kernel)?;
        let path = write_decision_kernel(root.path(), &kernel, &bytes)?;
        assert!(path.ends_with("blueprint.decision.chair-rental-evidence.json"));
        assert_eq!(kernel, read_decision_kernel(root.path(), &kernel.id)?);
        Ok(())
    }

    #[test]
    fn rust_repository_index_and_architecture_are_deterministic_and_source_traced()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        std::fs::create_dir_all(root.path().join("src"))?;
        std::fs::create_dir_all(root.path().join("tests"))?;
        std::fs::create_dir_all(root.path().join("crates/example"))?;
        std::fs::write(
            root.path().join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/example\"]\n\n[workspace.dependencies]\nserde = \"1\"\n",
        )?;
        std::fs::write(
            root.path().join("src/lib.rs"),
            "use serde::Serialize;\npub struct Example;\n#[test]\nfn proves_example() {}\n",
        )?;
        std::fs::write(
            root.path().join("tests/integration.rs"),
            "#[test]\nfn integration() {}\n",
        )?;
        let first = load_repository_index(root.path(), "abc123")?;
        let second = load_repository_index(root.path(), "abc123")?;
        assert_eq!(first, second);
        assert!(
            first
                .facts
                .iter()
                .any(|fact| fact.kind == RepositoryFactKind::Dependency)
        );
        assert!(
            first
                .facts
                .iter()
                .any(|fact| fact.kind == RepositoryFactKind::Symbol)
        );
        assert_eq!(
            canonical_repository_index_bytes(&first)?,
            canonical_repository_index_bytes(&second)?
        );
        let index_bytes = serde_json::to_vec(&first)?;
        write_repository_index(root.path(), &first, &index_bytes)?;
        assert_eq!(first, read_repository_index(root.path(), "abc123")?);
        let architecture = architecture_snapshot(&first)?;
        assert!(
            architecture
                .nodes
                .iter()
                .any(|node| node.kind == ArchitectureKind::Module)
        );
        assert_eq!(
            canonical_architecture_snapshot_bytes(&architecture)?,
            canonical_architecture_snapshot_bytes(&architecture)?
        );
        let architecture_bytes = serde_json::to_vec(&architecture)?;
        write_architecture_snapshot(root.path(), &architecture, &architecture_bytes)?;
        assert_eq!(
            architecture,
            read_architecture_snapshot(root.path(), "abc123")?
        );
        let cone =
            repository_change_cone(&first, &["src/lib.rs".to_owned()], &["src/bin".to_owned()]);
        assert!(
            cone.affected_modules
                .iter()
                .any(|path| path == "src/lib.rs")
        );
        assert!(
            cone.affected_interfaces
                .iter()
                .any(|symbol| symbol.starts_with("pub struct Example"))
        );
        assert!(
            cone.unaffected_components
                .iter()
                .any(|member| member == "crates/example")
        );
        Ok(())
    }

    #[test]
    fn action_contracts_round_trip_through_git_backed_projection()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let objective = BuildObjective {
            objective: node("blueprint.objective.source")?,
            source_outcome: node("blueprint.outcome.source")?,
            proof_obligations: vec![node("blueprint.obligation.source")?],
            decisions: Vec::new(),
            architecture_change: Vec::new(),
            dependency_closure: vec![node("blueprint.obligation.source")?],
            expected_repository_delta: vec!["crates/demo/src/lib.rs".to_owned()],
            completion_evidence: vec!["cargo test -p demo".to_owned()],
            reversibility: Reversibility::Reversible,
            priority: "central".to_owned(),
            risk: "bounded".to_owned(),
            status: ObjectiveStatus::Ready,
        };
        let objective_bytes = canonical_build_objective_bytes(&objective)?;
        write_build_objective(root.path(), &objective, &objective_bytes)?;
        assert_eq!(
            read_build_objective(root.path(), "blueprint.objective.source")?,
            objective
        );
        let packet = ActionPacket {
            packet: node("blueprint.packet.source")?,
            objective: objective.objective.clone(),
            governing_terms: vec![TermRef {
                id: TermId::new("blueprint.action-packet")?,
                version: TermVersion::new(1)?,
            }],
            requirements: objective.proof_obligations.clone(),
            decisions: Vec::new(),
            affected_architecture: Vec::new(),
            allowed_paths: vec!["crates/demo/src/lib.rs".to_owned()],
            forbidden_paths: vec!["migrations".to_owned()],
            required_interfaces: vec!["Demo::run".to_owned()],
            invariants: vec!["No stale dependency".to_owned()],
            non_goals: vec!["No execution".to_owned()],
            required_commands: vec!["cargo test -p demo".to_owned()],
            acceptance_tests: vec!["proof passes".to_owned()],
            known_holes: Vec::new(),
            execution_budget: "one bounded action".to_owned(),
            reversibility: Reversibility::Reversible,
            source_artifact_hash: "a".repeat(64),
        };
        let packet_bytes = canonical_action_packet_bytes(&packet)?;
        write_action_packet(root.path(), &packet, &packet_bytes)?;
        assert_eq!(
            read_action_packet(root.path(), "blueprint.packet.source")?,
            packet
        );
        Ok(())
    }

    #[test]
    fn execution_record_round_trips_with_deterministic_validation_evidence()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let execution = ExecutionRecord {
            execution: NodeRef {
                id: NodeId::new("blueprint.execution.demo")?,
                version: TermVersion::new(1)?,
            },
            packet: NodeRef {
                id: NodeId::new("blueprint.packet.demo")?,
                version: TermVersion::new(1)?,
            },
            baseline_commit: "a".repeat(40),
            worktree: "/tmp/blueprint-worktree".to_owned(),
            configuration: "deterministic-test".to_owned(),
            allowed_paths: vec!["crates/demo/src/lib.rs".to_owned()],
            commands: vec!["cargo test -p demo".to_owned()],
            candidate_commit: Some("b".repeat(40)),
            validations: vec![ValidationResult {
                validator: "compile".to_owned(),
                obligation: "candidate compiles".to_owned(),
                passed: true,
                evidence: "exit 0".to_owned(),
            }],
            status: ExecutionStatus::Accepted,
            failure_class: None,
        };
        let bytes = canonical_execution_record_bytes(&execution)?;
        write_execution_record(root.path(), &execution, &bytes)?;
        assert_eq!(
            read_execution_record(root.path(), "blueprint.execution.demo")?,
            execution
        );
        Ok(())
    }

    #[test]
    fn bounded_execution_rejects_non_allowlisted_programs() -> Result<(), Box<dyn std::error::Error>>
    {
        let root = tempfile::tempdir()?;
        let output = run_bounded_command(root.path(), "cargo --version")?;
        assert!(output.contains("cargo"));
        assert!(run_bounded_command(root.path(), "sh -c true").is_err());
        Ok(())
    }

    #[test]
    fn persistent_loop_state_round_trips_as_authoritative_json()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let state = BuildLoopState {
            horizon: NodeRef {
                id: NodeId::new("blueprint.horizon.demo")?,
                version: TermVersion::new(1)?,
            },
            active_milestone: "m8".to_owned(),
            objectives: Vec::new(),
            executions: Vec::new(),
            stop_reason: None,
        };
        let bytes = canonical_build_loop_state_bytes(&state)?;
        write_build_loop_state(root.path(), &bytes)?;
        assert_eq!(read_build_loop_state(root.path())?, state);
        Ok(())
    }

    #[test]
    fn frozen_corpus_manifest_round_trips_as_canonical_json()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let artifact = NodeRef {
            id: NodeId::new("blueprint.goal.demo")?,
            version: TermVersion::new(1)?,
        };
        let manifest = FrozenCorpusManifest {
            schema_version: 1,
            trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
            entries: vec![
                CorpusEntry {
                    artifact: artifact.clone(),
                    source: "goal-b".to_owned(),
                    sha256: "b".repeat(64),
                },
                CorpusEntry {
                    artifact,
                    source: "goal-a".to_owned(),
                    sha256: "a".repeat(64),
                },
            ],
            manifest_hash: "manifest".to_owned(),
        };
        let bytes = canonical_frozen_corpus_manifest_bytes(&manifest)?;
        write_frozen_corpus_manifest(root.path(), &bytes)?;
        assert_eq!(
            read_frozen_corpus_manifest(root.path())?.trusted_compiler,
            manifest.trusted_compiler
        );
        assert!(bytes.ends_with(b"\n"));
        Ok(())
    }

    #[test]
    fn differential_report_round_trips_through_git_backed_evidence()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let artifact = NodeRef {
            id: NodeId::new("blueprint.artifact.report")?,
            version: TermVersion::new(1)?,
        };
        let report = DifferentialReport {
            trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
            candidate_compiler: "candidate/commit".to_owned(),
            differences: vec![DifferentialDifference {
                artifact,
                trusted_sha256: "a".repeat(64),
                candidate_sha256: "b".repeat(64),
                classification: "output_difference_requires_review".to_owned(),
            }],
            eligible_for_review: false,
        };
        let bytes = canonical_differential_report_bytes(&report)?;
        write_differential_report(root.path(), &report, &bytes)?;
        assert_eq!(
            read_differential_report(root.path(), "candidate/commit")?,
            report
        );
        Ok(())
    }

    #[test]
    fn self_hosting_review_round_trips_as_git_backed_promotion_evidence()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let review = SelfHostingReview {
            trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
            candidate_compiler: "candidate/commit".to_owned(),
            corpus_manifest_hash: "a".repeat(64),
            differential: DifferentialReport {
                trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
                candidate_compiler: "candidate/commit".to_owned(),
                differences: Vec::new(),
                eligible_for_review: true,
            },
            protected_subsystems: vec!["semantic-term-lifecycle".to_owned()],
            approval_evidence: Some("human approval record".to_owned()),
            rollback_reference: "blueprint-m8-v0.9.0".to_owned(),
            disposition: PromotionDisposition::ReviewRequired,
        };
        let bytes = canonical_self_hosting_review_bytes(&review)?;
        write_self_hosting_review(root.path(), &review, &bytes)?;
        assert_eq!(
            read_self_hosting_review(root.path(), "candidate/commit")?,
            review
        );
        Ok(())
    }

    #[test]
    fn self_hosting_promotion_round_trips_as_canonical_lifecycle_evidence()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let review = SelfHostingReview {
            trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
            candidate_compiler: "candidate/commit".to_owned(),
            corpus_manifest_hash: "a".repeat(64),
            differential: DifferentialReport {
                trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
                candidate_compiler: "candidate/commit".to_owned(),
                differences: Vec::new(),
                eligible_for_review: true,
            },
            protected_subsystems: vec!["semantic-term-lifecycle".to_owned()],
            approval_evidence: Some("human approval record".to_owned()),
            rollback_reference: "blueprint-m8-v0.9.0".to_owned(),
            disposition: PromotionDisposition::HumanApproved,
        };
        let promotion = SelfHostingPromotion {
            review,
            candidate_commit: "candidate/commit".to_owned(),
            release_tag: "blueprint-m9-v1.0.8".to_owned(),
            validator_artifact_hash: "b".repeat(64),
            status: PromotionStatus::RolledBack,
        };
        let bytes = canonical_self_hosting_promotion_bytes(&promotion)?;
        write_self_hosting_promotion(root.path(), &promotion, &bytes)?;
        assert_eq!(
            read_self_hosting_promotion(root.path(), "candidate/commit")?,
            promotion
        );
        assert!(bytes.ends_with(b"\n"));
        Ok(())
    }

    #[test]
    fn trusted_validator_artifact_round_trips_as_version_independent_evidence()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let artifact = TrustedValidatorArtifact {
            schema_version: 1,
            trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
            candidate_compiler: "candidate/bridge".to_owned(),
            corpus_manifest_hash: "a".repeat(64),
            differences: Vec::new(),
            eligible_for_review: true,
            artifact_hash: "b".repeat(64),
        };
        let bytes = canonical_trusted_validator_artifact_bytes(&artifact)?;
        write_trusted_validator_artifact(root.path(), &artifact, &bytes)?;
        assert_eq!(read_trusted_validator_artifact(root.path())?, artifact);
        assert!(bytes.ends_with(b"\n"));
        Ok(())
    }

    #[test]
    fn workbench_projection_round_trips_as_git_backed_read_only_state()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let projection = WorkbenchProjection {
            schema_version: 1,
            compiler_version: "1.0.14".to_owned(),
            active_milestone: "m10-operational-workbench".to_owned(),
            source: Default::default(),
            goal_compilations: Vec::new(),
            graph: None,
            loop_state: None,
            application_evidence: Vec::new(),
            operation_results: Vec::new(),
            artifact_hash: "a".repeat(64),
        };
        let bytes = canonical_workbench_projection_bytes(&projection)?;
        write_workbench_projection(root.path(), &bytes)?;
        assert_eq!(read_workbench_projection(root.path())?, projection);
        assert!(bytes.ends_with(b"\n"));
        Ok(())
    }

    #[test]
    fn workbench_operation_result_round_trips_as_rejection_evidence()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let result = WorkbenchOperationResult {
            proposal: WorkbenchMutationProposal {
                schema_version: 1,
                operation: node("blueprint.operation.rejected")?,
                target: node("blueprint.milestone.m10")?,
                mutation: WorkbenchMutation::SetActiveMilestone {
                    milestone: "m11".to_owned(),
                },
                source_artifact_hash: "a".repeat(64),
                rationale: "fixture rejection".to_owned(),
            },
            disposition: WorkbenchOperationDisposition::Rejected,
            reason: Some("source artifact is stale".to_owned()),
        };
        let bytes = canonical_workbench_operation_result_bytes(&result)?;
        write_workbench_operation_result(root.path(), &result, &bytes)?;
        assert_eq!(
            read_workbench_operation_result(root.path(), "blueprint.operation.rejected")?,
            result
        );
        assert_eq!(
            read_all_workbench_operation_results(root.path())?,
            vec![result]
        );
        assert!(bytes.ends_with(b"\n"));
        Ok(())
    }

    #[test]
    fn workbench_application_evidence_round_trips_with_pre_and_post_hashes()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let evidence = WorkbenchApplicationEvidence {
            result: WorkbenchOperationResult {
                proposal: WorkbenchMutationProposal {
                    schema_version: 1,
                    operation: node("blueprint.operation.applied")?,
                    target: node("blueprint.objective.demo")?,
                    mutation: WorkbenchMutation::SetObjectiveStatus {
                        status: ObjectiveStatus::Packetized,
                    },
                    source_artifact_hash: "a".repeat(64),
                    rationale: "bounded application fixture".to_owned(),
                },
                disposition: WorkbenchOperationDisposition::Accepted,
                reason: None,
            },
            pre_state_hash: "a".repeat(64),
            post_state_hash: Some("b".repeat(64)),
            authoritative_path: ".blueprint/loop/state-v1.json".to_owned(),
        };
        let bytes = canonical_workbench_application_evidence_bytes(&evidence)?;
        write_workbench_application_evidence(root.path(), &evidence, &bytes)?;
        assert_eq!(
            read_workbench_application_evidence(root.path(), "blueprint.operation.applied")?,
            evidence
        );
        assert_eq!(
            read_all_workbench_application_evidence(root.path())?,
            vec![evidence]
        );
        assert!(bytes.ends_with(b"\n"));
        Ok(())
    }
}
