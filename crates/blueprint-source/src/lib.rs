//! Deterministic Markdown/TOML source parsing and canonical rendering.

use blueprint_domain::{
    DecisionKernel, DecisionPhrase, EdgeId, GoalId, GoalSource, GoalStatus, GraphEdge, GraphNode,
    GraphState, IdentifierError, InvalidationDirection, NodeId, NodeKind, NodeRef, NodeStatus,
    OutcomeProofContract, ProjectSource, Relationship, SemanticTerm, SourceHash, SourceRef, TermId,
    TermRef, TermStatus, TermVersion,
};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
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
        parse_goal, parse_graph_edge, parse_graph_node, parse_term, read_decision_kernel,
        read_outcome_proof_contract, render_goal, render_graph_edge, render_graph_node,
        render_term, write_decision_kernel, write_outcome_proof_contract,
    };
    use blueprint_domain::{NodeId, NodeRef, OutcomeProofContract, SourceRef, TermVersion};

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
}
