//! Deterministic semantic-source, graph, and accepted-baseline validation.

use blueprint_domain::{
    EdgeId, ExecutionRecord, ExecutionStatus, GoalSource, GraphState, NodeRef, SemanticTerm,
    TermId, TermRef, TermStatus, TermVersion,
};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// A violated M0 source or locked-version invariant.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum ValidationError {
    /// Two terms claim the same exact identity.
    #[error("duplicate semantic term `{id}@{version}`")]
    DuplicateTerm {
        /// Duplicated semantic term ID.
        id: TermId,
        /// Duplicated semantic term version.
        version: TermVersion,
    },
    /// Two goals claim the same exact identity.
    #[error("duplicate goal `{id}@{version}`")]
    DuplicateGoal {
        /// Duplicated goal ID.
        id: blueprint_domain::GoalId,
        /// Duplicated goal version.
        version: TermVersion,
    },
    /// A public domain record omitted content required by the M0 schema.
    #[error("semantic term `{id}@{version}` has empty required field `{field}`")]
    EmptyRequiredField {
        /// Invalid semantic term ID.
        id: TermId,
        /// Invalid semantic term version.
        version: TermVersion,
        /// Empty required field.
        field: &'static str,
    },
    /// A set-like semantic collection contained a duplicate value.
    #[error("semantic term `{id}@{version}` repeats `{value}` in `{field}`")]
    DuplicateDefinitionValue {
        /// Invalid semantic term ID.
        id: TermId,
        /// Invalid semantic term version.
        version: TermVersion,
        /// Set-like definition field.
        field: &'static str,
        /// Repeated value.
        value: String,
    },
    /// A goal repeats a governing term reference.
    #[error("goal `{goal}` repeats governing term `{term_id}@{term_version}`")]
    DuplicateGoverningTerm {
        /// Invalid goal ID.
        goal: blueprint_domain::GoalId,
        /// Repeated term ID.
        term_id: TermId,
        /// Repeated term version.
        term_version: TermVersion,
    },
    /// A locked baseline version disappeared from current source.
    #[error("locked semantic term `{id}@{version}` was removed")]
    LockedTermRemoved {
        /// Removed semantic term ID.
        id: TermId,
        /// Removed semantic term version.
        version: TermVersion,
    },
    /// A locked baseline version was changed back to draft.
    #[error("locked semantic term `{id}@{version}` cannot be unlocked")]
    LockedTermUnlocked {
        /// Unlocked semantic term ID.
        id: TermId,
        /// Unlocked semantic term version.
        version: TermVersion,
    },
    /// Canonical meaning changed at an existing locked ID and version.
    #[error("locked semantic term `{id}@{version}` changed in place; create a new version")]
    LockedTermMutation {
        /// Mutated semantic term ID.
        id: TermId,
        /// Mutated semantic term version.
        version: TermVersion,
    },
    /// Two nodes claim the same exact graph identity.
    #[error("duplicate graph node `{0}`")]
    DuplicateNode(NodeRef),
    /// Two graph edges claim the same stable identity.
    #[error("duplicate graph edge `{0}`")]
    DuplicateEdge(EdgeId),
    /// A graph node omitted required human-readable content.
    #[error("graph node `{node}` has empty required field `{field}`")]
    EmptyGraphNodeField {
        /// Node with incomplete source.
        node: NodeRef,
        /// Empty schema field.
        field: &'static str,
    },
    /// An edge omitted its provenance-bearing rationale.
    #[error("graph edge `{0}` has empty rationale")]
    EmptyEdgeRationale(EdgeId),
    /// An edge endpoint does not exist at its exact version.
    #[error("graph edge `{edge}` references missing node `{node}`")]
    MissingEdgeEndpoint {
        /// Invalid edge.
        edge: EdgeId,
        /// Missing exact endpoint.
        node: NodeRef,
    },
    /// An edge attempted to connect a node to itself.
    #[error("graph edge `{edge}` is a self-edge on `{node}`")]
    SelfEdge {
        /// Invalid edge.
        edge: EdgeId,
        /// Repeated endpoint.
        node: NodeRef,
    },
    /// Directed invalidation arcs did not admit an acyclic ordering.
    #[error("dependency propagation contains a cycle involving {nodes:?}")]
    DependencyCycle {
        /// Canonically ordered nodes that remained after acyclic elimination.
        nodes: Vec<NodeRef>,
    },
    /// An execution record omitted a required immutable field.
    #[error("execution record `{execution}` has empty required field `{field}`")]
    EmptyExecutionField {
        /// Execution identity.
        execution: NodeRef,
        /// Missing field.
        field: &'static str,
    },
    /// An accepted execution did not provide complete passing validation.
    #[error("execution record `{0}` cannot be accepted without passing validations")]
    AcceptedWithoutPassingValidation(NodeRef),
    /// A terminal rejection or escalation omitted a failure classification.
    #[error("execution record `{0}` requires a failure classification")]
    MissingFailureClassification(NodeRef),
}

/// Validates immutable execution-record completeness and acceptance authority.
pub fn validate_execution_record(record: &ExecutionRecord) -> Result<(), ValidationError> {
    for (field, value) in [
        ("baseline_commit", record.baseline_commit.as_str()),
        ("worktree", record.worktree.as_str()),
        ("configuration", record.configuration.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(ValidationError::EmptyExecutionField {
                execution: record.execution.clone(),
                field,
            });
        }
    }
    if record.status == ExecutionStatus::Accepted
        && (record.validations.is_empty() || record.validations.iter().any(|result| !result.passed))
    {
        return Err(ValidationError::AcceptedWithoutPassingValidation(
            record.execution.clone(),
        ));
    }
    if matches!(
        record.status,
        ExecutionStatus::Rejected
            | ExecutionStatus::RepairRequired
            | ExecutionStatus::DomainInputRequired
            | ExecutionStatus::ArchitectureDecisionRequired
            | ExecutionStatus::SecurityApprovalRequired
    ) && record.failure_class.is_none()
    {
        return Err(ValidationError::MissingFailureClassification(
            record.execution.clone(),
        ));
    }
    Ok(())
}

/// Validates required fields, set semantics, and unique term identities.
pub fn validate_registry(terms: &[SemanticTerm]) -> Result<(), ValidationError> {
    let mut identities = BTreeSet::new();
    for term in terms {
        let identity = (term.id.clone(), term.version);
        if !identities.insert(identity) {
            return Err(ValidationError::DuplicateTerm {
                id: term.id.clone(),
                version: term.version,
            });
        }
        validate_required_term_fields(term)?;
        validate_unique_values(term, "scope", &term.scope)?;
        validate_unique_values(term, "exclusions", &term.exclusions)?;
        validate_unique_values(term, "implications", &term.implications)?;
        validate_unique_values(term, "examples", &term.examples)?;
        validate_unique_values(term, "counterexamples", &term.counterexamples)?;
    }
    Ok(())
}

/// Validates unique goal identities and governing references.
pub fn validate_goals(goals: &[GoalSource]) -> Result<(), ValidationError> {
    let mut identities = BTreeSet::new();
    for goal in goals {
        if !identities.insert((goal.id.clone(), goal.version)) {
            return Err(ValidationError::DuplicateGoal {
                id: goal.id.clone(),
                version: goal.version,
            });
        }
        let mut governing = BTreeSet::<TermRef>::new();
        for term in &goal.governing_terms {
            if !governing.insert(term.clone()) {
                return Err(ValidationError::DuplicateGoverningTerm {
                    goal: goal.id.clone(),
                    term_id: term.id.clone(),
                    term_version: term.version,
                });
            }
        }
    }
    Ok(())
}

/// Compares current terms with an explicitly selected accepted baseline.
///
/// Every baseline version marked `locked` must remain present, locked, and
/// canonically equal. Meaning may change only under a new version.
pub fn validate_locked_terms(
    baseline: &[SemanticTerm],
    current: &[SemanticTerm],
) -> Result<(), ValidationError> {
    validate_registry(baseline)?;
    validate_registry(current)?;
    let current_by_identity = current
        .iter()
        .map(|term| ((term.id.clone(), term.version), term))
        .collect::<BTreeMap<_, _>>();

    for previous in baseline
        .iter()
        .filter(|term| term.status == TermStatus::Locked)
    {
        let identity = (previous.id.clone(), previous.version);
        let Some(candidate) = current_by_identity.get(&identity) else {
            return Err(ValidationError::LockedTermRemoved {
                id: previous.id.clone(),
                version: previous.version,
            });
        };
        if candidate.status != TermStatus::Locked {
            return Err(ValidationError::LockedTermUnlocked {
                id: previous.id.clone(),
                version: previous.version,
            });
        }
        if canonical_term(previous) != canonical_term(candidate) {
            return Err(ValidationError::LockedTermMutation {
                id: previous.id.clone(),
                version: previous.version,
            });
        }
    }
    Ok(())
}

/// Validates graph identities, endpoint closure, required content, and acyclicity.
pub fn validate_graph(graph: &GraphState) -> Result<(), ValidationError> {
    let mut nodes = BTreeSet::new();
    for node in &graph.nodes {
        let reference = node.reference();
        if !nodes.insert(reference.clone()) {
            return Err(ValidationError::DuplicateNode(reference));
        }
        for (field, value) in [
            ("title", node.title.as_str()),
            ("statement", node.statement.as_str()),
        ] {
            if value.trim().is_empty() {
                return Err(ValidationError::EmptyGraphNodeField {
                    node: reference.clone(),
                    field,
                });
            }
        }
    }

    let mut edge_ids = BTreeSet::new();
    let mut adjacency = nodes
        .iter()
        .cloned()
        .map(|node| (node, BTreeSet::new()))
        .collect::<BTreeMap<_, _>>();
    let mut incoming = nodes
        .iter()
        .cloned()
        .map(|node| (node, 0_u64))
        .collect::<BTreeMap<_, _>>();

    for edge in &graph.edges {
        if !edge_ids.insert(edge.id.clone()) {
            return Err(ValidationError::DuplicateEdge(edge.id.clone()));
        }
        if edge.rationale.trim().is_empty() {
            return Err(ValidationError::EmptyEdgeRationale(edge.id.clone()));
        }
        if edge.from == edge.to {
            return Err(ValidationError::SelfEdge {
                edge: edge.id.clone(),
                node: edge.from.clone(),
            });
        }
        for endpoint in [&edge.from, &edge.to] {
            if !nodes.contains(endpoint) {
                return Err(ValidationError::MissingEdgeEndpoint {
                    edge: edge.id.clone(),
                    node: endpoint.clone(),
                });
            }
        }
        if let Some((upstream, dependent)) = edge.propagation_arc() {
            let dependents = adjacency.get_mut(upstream).ok_or_else(|| {
                ValidationError::MissingEdgeEndpoint {
                    edge: edge.id.clone(),
                    node: upstream.clone(),
                }
            })?;
            if dependents.insert(dependent.clone()) {
                let degree = incoming.get_mut(dependent).ok_or_else(|| {
                    ValidationError::MissingEdgeEndpoint {
                        edge: edge.id.clone(),
                        node: dependent.clone(),
                    }
                })?;
                *degree = degree.saturating_add(1);
            }
        }
    }

    validate_acyclic(&adjacency, &incoming)
}

fn validate_acyclic(
    adjacency: &BTreeMap<NodeRef, BTreeSet<NodeRef>>,
    incoming: &BTreeMap<NodeRef, u64>,
) -> Result<(), ValidationError> {
    let mut remaining = incoming.clone();
    let mut ready = remaining
        .iter()
        .filter(|(_, degree)| **degree == 0)
        .map(|(node, _)| node.clone())
        .collect::<BTreeSet<_>>();
    let mut visited = 0_usize;

    while let Some(node) = ready.pop_first() {
        visited = visited.saturating_add(1);
        if let Some(dependents) = adjacency.get(&node) {
            for dependent in dependents {
                if let Some(degree) = remaining.get_mut(dependent) {
                    *degree = degree.saturating_sub(1);
                    if *degree == 0 {
                        ready.insert(dependent.clone());
                    }
                }
            }
        }
    }

    if visited == remaining.len() {
        return Ok(());
    }
    let nodes = remaining
        .into_iter()
        .filter(|(_, degree)| *degree > 0)
        .map(|(node, _)| node)
        .collect();
    Err(ValidationError::DependencyCycle { nodes })
}

fn validate_required_term_fields(term: &SemanticTerm) -> Result<(), ValidationError> {
    for (field, value) in [
        ("title", term.title.as_str()),
        ("definition", term.definition.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(ValidationError::EmptyRequiredField {
                id: term.id.clone(),
                version: term.version,
                field,
            });
        }
    }
    for (field, values) in [
        ("scope", &term.scope),
        ("exclusions", &term.exclusions),
        ("implications", &term.implications),
    ] {
        if values.is_empty() || values.iter().any(|value| value.trim().is_empty()) {
            return Err(ValidationError::EmptyRequiredField {
                id: term.id.clone(),
                version: term.version,
                field,
            });
        }
    }
    Ok(())
}

fn validate_unique_values(
    term: &SemanticTerm,
    field: &'static str,
    values: &[String],
) -> Result<(), ValidationError> {
    let mut found = BTreeSet::new();
    for value in values {
        let value = value.trim().to_owned();
        if !found.insert(value.clone()) {
            return Err(ValidationError::DuplicateDefinitionValue {
                id: term.id.clone(),
                version: term.version,
                field,
                value,
            });
        }
    }
    Ok(())
}

fn canonical_term(term: &SemanticTerm) -> SemanticTerm {
    let mut canonical = term.clone();
    canonical.title = canonical.title.trim().to_owned();
    canonical.definition = canonical.definition.trim().to_owned();
    for values in [
        &mut canonical.scope,
        &mut canonical.exclusions,
        &mut canonical.implications,
        &mut canonical.examples,
        &mut canonical.counterexamples,
    ] {
        for value in values.iter_mut() {
            *value = value.trim().to_owned();
        }
        values.sort();
    }
    canonical
}

#[cfg(test)]
mod tests {
    use super::{
        ValidationError, validate_execution_record, validate_graph, validate_locked_terms,
        validate_registry,
    };
    use blueprint_domain::{
        EdgeId, GraphEdge, GraphNode, GraphState, InvalidationDirection, NodeId, NodeKind, NodeRef,
        NodeStatus, Relationship, SemanticTerm, SourceHash, SourceRef, TermId, TermStatus,
        TermVersion,
    };

    fn term(version: u32, definition: &str) -> Result<SemanticTerm, Box<dyn std::error::Error>> {
        Ok(SemanticTerm {
            id: TermId::new("language.semantic-term")?,
            version: TermVersion::new(version)?,
            status: TermStatus::Locked,
            scope: vec!["blueprint-compiler".to_owned()],
            title: "Semantic term".to_owned(),
            definition: definition.to_owned(),
            exclusions: vec!["Unresolved phrase.".to_owned()],
            implications: vec!["Meaning is reusable.".to_owned()],
            examples: Vec::new(),
            counterexamples: Vec::new(),
        })
    }

    #[test]
    fn duplicate_id_and_version_fail() -> Result<(), Box<dyn std::error::Error>> {
        let item = term(1, "Original meaning.")?;
        let error = validate_registry(&[item.clone(), item]);
        assert!(matches!(error, Err(ValidationError::DuplicateTerm { .. })));
        Ok(())
    }

    #[test]
    fn locked_version_mutation_fails() -> Result<(), Box<dyn std::error::Error>> {
        let baseline = vec![term(1, "Original meaning.")?];
        let current = vec![term(1, "Changed meaning.")?];
        let error = validate_locked_terms(&baseline, &current);
        assert!(matches!(
            error,
            Err(ValidationError::LockedTermMutation { .. })
        ));
        Ok(())
    }

    #[test]
    fn meaning_change_requires_and_accepts_a_new_version() -> Result<(), Box<dyn std::error::Error>>
    {
        let version_one = term(1, "Original meaning.")?;
        let baseline = vec![version_one.clone()];
        let current = vec![version_one, term(2, "Changed meaning.")?];
        assert_eq!(validate_locked_terms(&baseline, &current), Ok(()));
        Ok(())
    }

    #[test]
    fn locked_version_cannot_be_removed_or_unlocked() -> Result<(), Box<dyn std::error::Error>> {
        let locked = term(1, "Original meaning.")?;
        assert!(matches!(
            validate_locked_terms(std::slice::from_ref(&locked), &[]),
            Err(ValidationError::LockedTermRemoved { .. })
        ));
        let mut unlocked = locked.clone();
        unlocked.status = blueprint_domain::TermStatus::Draft;
        assert!(matches!(
            validate_locked_terms(&[locked], &[unlocked]),
            Err(ValidationError::LockedTermUnlocked { .. })
        ));
        Ok(())
    }

    fn graph_node(id: &str) -> Result<GraphNode, Box<dyn std::error::Error>> {
        Ok(GraphNode {
            id: NodeId::new(id)?,
            version: TermVersion::new(1)?,
            kind: NodeKind::Requirement,
            status: NodeStatus::Current,
            source: SourceRef::new(format!(".blueprint/graph/nodes/{id}.md"))?,
            source_hash: SourceHash::new("a".repeat(64))?,
            title: id.to_owned(),
            statement: "A bounded assertion.".to_owned(),
        })
    }

    fn graph_edge(
        id: &str,
        from: &GraphNode,
        to: &GraphNode,
    ) -> Result<GraphEdge, Box<dyn std::error::Error>> {
        Ok(GraphEdge {
            id: EdgeId::new(id)?,
            relationship: Relationship::Requires,
            from: from.reference(),
            to: to.reference(),
            invalidation: InvalidationDirection::FromTo,
            source: SourceRef::new(format!(".blueprint/graph/edges/{id}.md"))?,
            rationale: "The downstream node depends on the upstream node.".to_owned(),
        })
    }

    #[test]
    fn graph_rejects_missing_endpoints() -> Result<(), Box<dyn std::error::Error>> {
        let upstream = graph_node("blueprint.requirement.upstream")?;
        let missing = graph_node("blueprint.requirement.missing")?;
        let graph = GraphState {
            nodes: vec![upstream.clone()],
            edges: vec![graph_edge("blueprint.edge.missing", &upstream, &missing)?],
        };
        assert!(matches!(
            validate_graph(&graph),
            Err(ValidationError::MissingEdgeEndpoint { .. })
        ));
        Ok(())
    }

    #[test]
    fn graph_rejects_dependency_cycles() -> Result<(), Box<dyn std::error::Error>> {
        let first = graph_node("blueprint.requirement.first")?;
        let second = graph_node("blueprint.requirement.second")?;
        let graph = GraphState {
            nodes: vec![first.clone(), second.clone()],
            edges: vec![
                graph_edge("blueprint.edge.first-second", &first, &second)?,
                graph_edge("blueprint.edge.second-first", &second, &first)?,
            ],
        };
        assert!(matches!(
            validate_graph(&graph),
            Err(ValidationError::DependencyCycle { .. })
        ));
        Ok(())
    }

    #[test]
    fn non_propagating_relationship_does_not_form_a_cycle() -> Result<(), Box<dyn std::error::Error>>
    {
        let first = graph_node("blueprint.requirement.first")?;
        let second = graph_node("blueprint.requirement.second")?;
        let forward = graph_edge("blueprint.edge.first-second", &first, &second)?;
        let mut informational = graph_edge("blueprint.edge.second-first", &second, &first)?;
        informational.invalidation = InvalidationDirection::None;
        let graph = GraphState {
            nodes: vec![first, second],
            edges: vec![forward, informational],
        };
        assert_eq!(validate_graph(&graph), Ok(()));
        Ok(())
    }

    #[test]
    fn execution_acceptance_requires_all_validations_and_rejection_class()
    -> Result<(), Box<dyn std::error::Error>> {
        let execution = blueprint_domain::ExecutionRecord {
            execution: NodeRef {
                id: NodeId::new("blueprint.execution.validation")?,
                version: TermVersion::new(1)?,
            },
            packet: NodeRef {
                id: NodeId::new("blueprint.packet.validation")?,
                version: TermVersion::new(1)?,
            },
            baseline_commit: "a".repeat(40),
            worktree: "/tmp/worktree".to_owned(),
            configuration: "test".to_owned(),
            allowed_paths: vec!["src/lib.rs".to_owned()],
            commands: vec!["cargo test".to_owned()],
            candidate_commit: Some("b".repeat(40)),
            validations: vec![blueprint_domain::ValidationResult {
                validator: "compile".to_owned(),
                obligation: "compile".to_owned(),
                passed: false,
                evidence: "exit 1".to_owned(),
            }],
            status: blueprint_domain::ExecutionStatus::Accepted,
            failure_class: None,
        };
        assert!(matches!(
            validate_execution_record(&execution),
            Err(ValidationError::AcceptedWithoutPassingValidation(_))
        ));
        let mut rejected = execution;
        rejected.status = blueprint_domain::ExecutionStatus::Rejected;
        rejected.failure_class = Some(blueprint_domain::FailureClass::Validator);
        assert_eq!(validate_execution_record(&rejected), Ok(()));
        Ok(())
    }
}
