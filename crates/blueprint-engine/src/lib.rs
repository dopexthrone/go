//! Replaceable compile-time passes and deterministic M0 artifact formation.

use blueprint_domain::{
    ActionPacket, BlockingQuestion, BuildLoopState, BuildObjective, CandidateDisposition,
    CandidateResolution, ClaimAdmissionDisposition, ClaimEvidenceRequirement, ClaimEvidenceState,
    ContinuationRecord, ContinuationStatus, ControlledClaimAdmission, ControlledGoalCompilation,
    ControlledGoalReadiness, ControlledGoalSource, ControlledSourceSegmentKind,
    DecisionAlternative, DecisionEvidence, DecisionId, DecisionKernel, DecisionLifecycle,
    DerivationConfidence, DerivationProvenance, DerivedGoalRecord, DifferentialDifference,
    DifferentialReport, EvidenceObservationState, EvidenceQualification,
    EvidenceQualificationFailure, ExecutionRecord, ExecutionStatus, FrozenCorpusManifest,
    GoalCompilation, GoalId, GoalInteractionArtifact, GoalProposal, GoalReadiness, GoalSource,
    GraphState, HoleReason, IntentFrame, IntentFrameId, IntentLineage, LoopDecision,
    LoopStopReason, NodeId, NodeRef, NodeStatus, NovelClaimDisposition, NovelClaimLifecycle,
    ObservationRequirement, OutcomeProofContract, OutcomeProofKind, OutcomeProofRecord,
    OutcomeProofRelationship, OutcomeProofRelationshipKind, PassId, ProjectSource,
    QualifiedEvidenceRecord, QuestionId, Relationship, ResolutionBudgetDimension,
    ResolutionDisposition, ResolutionPacket, ResolvedPhrase, SelfHostingPromotion,
    SelfHostingReview, SemanticCandidate, SemanticClosure, SemanticClosureClaim, SemanticHole,
    SemanticInventoryStatus, SemanticTerm, TermId, TermRef, TermVersion, TrustedValidatorArtifact,
    WorkbenchApplicationEvidence, WorkbenchMutation, WorkbenchMutationProposal,
    WorkbenchOperationDisposition, WorkbenchOperationResult, WorkbenchProjection,
};
use blueprint_validation::{ValidationError, validate_goals, validate_graph, validate_registry};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

/// Typed state passed between M0 compiler passes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompilationState {
    /// Sorted authoritative semantic source.
    pub source: ProjectSource,
    /// Completed goal compilations, empty until the final semantic pass.
    pub goal_compilations: Vec<GoalCompilation>,
    /// Actual pass order observed by the pipeline.
    pub completed_passes: Vec<PassId>,
    registry_validated: bool,
    governing_terms_resolved: bool,
}

impl CompilationState {
    /// Starts compilation from sorted semantic source with no derived claims.
    #[must_use]
    pub fn new(source: ProjectSource) -> Self {
        Self {
            source,
            goal_compilations: Vec::new(),
            completed_passes: Vec::new(),
            registry_validated: false,
            governing_terms_resolved: false,
        }
    }
}

/// Immutable context shared by compile-time passes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompilerContext {
    /// Compiler version included in deterministic artifact identity.
    pub compiler_version: String,
}

/// Complete output of one replaceable compiler pass.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PassOutput {
    /// Next typed compilation state.
    pub state: CompilationState,
}

/// A deterministic compiler-pass failure at a typed subsystem boundary.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum PassError {
    /// Source registry validation failed.
    #[error(transparent)]
    Validation(#[from] ValidationError),
    /// Pass order omitted a required earlier state transition.
    #[error("compiler pass `{pass}` requires `{required}` first")]
    MissingPrecondition {
        /// Pass that could not execute.
        pass: PassId,
        /// Required earlier state.
        required: &'static str,
    },
    /// A declared governing term did not exist in the source registry.
    #[error("goal `{goal}` references unknown governing term `{term_id}@{term_version}`")]
    UnknownGoverningTerm {
        /// Goal with the invalid governing reference.
        goal: GoalId,
        /// Missing semantic term ID.
        term_id: TermId,
        /// Missing semantic term version.
        term_version: TermVersion,
    },
    /// A resolved phrase used a term not declared as governing its goal.
    #[error(
        "goal `{goal}` resolves phrase `{phrase}` to non-governing term `{term_id}@{term_version}`"
    )]
    PhraseTermNotGoverning {
        /// Goal containing the inconsistent declaration.
        goal: GoalId,
        /// Decision-bearing source phrase.
        phrase: String,
        /// Referenced semantic term ID.
        term_id: TermId,
        /// Referenced semantic term version.
        term_version: TermVersion,
    },
    /// A platform collection length could not be represented canonically.
    #[error("goal `{goal}` has more semantic holes than the u64 artifact schema can represent")]
    HoleCountOverflow {
        /// Goal whose detected-hole count exceeded the artifact schema.
        goal: GoalId,
    },
}

/// Replaceable compile-time pass boundary.
pub trait CompilerPass: Send + Sync {
    /// Stable pass identity used for ordering and duplicate rejection.
    fn id(&self) -> &PassId;

    /// Applies one pure state transition under immutable compiler context.
    fn execute(
        &self,
        input: &CompilationState,
        context: &CompilerContext,
    ) -> Result<PassOutput, PassError>;
}

/// Invalid compiler construction or execution.
#[derive(Debug, Error)]
pub enum EngineError {
    /// A configured pass ID appeared more than once.
    #[error("duplicate compiler pass ID `{0}`")]
    DuplicatePassId(PassId),
    /// A built-in pass ID violated the domain grammar.
    #[error(transparent)]
    InvalidPassId(#[from] blueprint_domain::IdentifierError),
    /// A compiler pass failed.
    #[error(transparent)]
    Pass(#[from] PassError),
    /// Artifact JSON serialization failed.
    #[error("canonical artifact serialization failed: {0}")]
    Serialization(String),
    /// Empty compiler version would make artifact identity unreconstructable.
    #[error("compiler version must not be empty")]
    EmptyCompilerVersion,
    /// A resolution packet violated its bounded, reviewable contract.
    #[error("invalid resolution packet: {0}")]
    InvalidResolutionPacket(&'static str),
    /// An intent frame omitted required provenance or proof obligations.
    #[error("invalid intent frame: {0}")]
    InvalidIntentFrame(&'static str),
    /// A controlled goal source cannot prove complete inventory under its typed grammar.
    #[error("invalid controlled goal source: {0}")]
    InvalidControlledGoalSource(&'static str),
    /// A typed evidence record omitted provenance required for qualification.
    #[error("invalid evidence record: {0}")]
    InvalidQualifiedEvidence(&'static str),
    /// A novel-claim lifecycle omitted or contradicted required retained state.
    #[error("invalid novel-claim lifecycle: {0}")]
    InvalidNovelClaimLifecycle(&'static str),
    /// A continuation record cannot safely resume the current authoritative loop state.
    #[error("invalid continuation record: {0}")]
    InvalidContinuationRecord(&'static str),
    /// A lineage operation named a frame absent from the supplied authoritative set.
    #[error("intent frame `{0}` was not found")]
    UnknownIntentFrame(IntentFrameId),
    /// Only an explicit superseding correction can invalidate a dependency cone.
    #[error("intent frame `{0}` is not a superseding correction")]
    NotIntentCorrection(IntentFrameId),
    /// Typed graph validation failed before traversal or serialization.
    #[error(transparent)]
    GraphValidation(#[from] ValidationError),
    /// A graph operation named a node that does not exist at the exact version.
    #[error("graph node `{0}` was not found")]
    UnknownGraphNode(NodeRef),
    /// A stale target reached an operation requiring current graph state.
    #[error("graph node `{0}` is stale and cannot compile")]
    StaleCompilationTarget(NodeRef),
    /// M2 proposal or answer validation failed before an authoritative write.
    #[error("invalid goal proposal field `{field}`")]
    InvalidGoalProposalField {
        /// Field that was empty or malformed.
        field: &'static str,
    },
    /// One proposal repeated an exact phrase.
    #[error("goal proposal repeats candidate phrase `{0}`")]
    DuplicateCandidatePhrase(String),
    /// The selected goal did not exist at its exact version.
    #[error("goal `{id}@{version}` was not found")]
    GoalNotFound {
        /// Missing goal ID.
        id: GoalId,
        /// Missing goal version.
        version: TermVersion,
    },
    /// The selected phrase did not remain an unresolved question.
    #[error("goal `{goal}@{version}` has no unresolved phrase `{phrase}`")]
    QuestionNotFound {
        /// Goal ID.
        goal: GoalId,
        /// Goal version.
        version: TermVersion,
        /// Phrase requested for answer.
        phrase: String,
    },
    /// An answer named a validly shaped but unregistered exact term.
    #[error("answer term `{id}@{version}` is not registered")]
    UnknownAnswerTerm {
        /// Candidate term ID.
        id: TermId,
        /// Candidate term version.
        version: TermVersion,
    },
    /// M3 cannot derive an authoritative contract while a blocking hole remains.
    #[error("goal `{goal}` has unresolved blocking semantic holes")]
    UnresolvedOutcome { goal: GoalId },
    /// Decision kernel field was empty or structurally inconsistent.
    #[error("invalid decision kernel field `{field}`")]
    InvalidDecisionKernel {
        /// Kernel field that failed validation.
        field: &'static str,
    },
    /// M6 objective or packet field was empty or structurally inconsistent.
    #[error("invalid action contract field `{field}`")]
    InvalidActionContract { field: &'static str },
    /// Persistent loop state omitted a required active horizon or milestone.
    #[error("invalid persistent loop state field `{field}`")]
    InvalidLoopState { field: &'static str },
}

/// Ordered, duplicate-free collection of replaceable compiler passes.
pub struct CompilerPipeline {
    passes: Vec<Box<dyn CompilerPass>>,
}

impl CompilerPipeline {
    /// Constructs a pipeline and rejects duplicate pass identities.
    pub fn new(passes: Vec<Box<dyn CompilerPass>>) -> Result<Self, EngineError> {
        let mut identities = BTreeSet::new();
        for pass in &passes {
            if !identities.insert(pass.id().clone()) {
                return Err(EngineError::DuplicatePassId(pass.id().clone()));
            }
        }
        Ok(Self { passes })
    }

    /// Constructs the only pass order authorized by the M0 design.
    pub fn m0() -> Result<Self, EngineError> {
        Self::new(vec![
            Box::new(ValidateRegistryPass::new()?),
            Box::new(ResolveGoverningTermsPass::new()?),
            Box::new(CompileGoalsPass::new()?),
        ])
    }

    /// Executes every pass in declared order and records the observed order.
    pub fn execute(
        &self,
        mut state: CompilationState,
        context: &CompilerContext,
    ) -> Result<CompilationState, EngineError> {
        for pass in &self.passes {
            state = pass.execute(&state, context)?.state;
            state.completed_passes.push(pass.id().clone());
        }
        Ok(state)
    }
}

/// Validates unique source identities and required term fields.
pub struct ValidateRegistryPass {
    id: PassId,
}

impl ValidateRegistryPass {
    fn new() -> Result<Self, blueprint_domain::IdentifierError> {
        Ok(Self {
            id: PassId::new("validate-registry")?,
        })
    }
}

impl CompilerPass for ValidateRegistryPass {
    fn id(&self) -> &PassId {
        &self.id
    }

    fn execute(
        &self,
        input: &CompilationState,
        _context: &CompilerContext,
    ) -> Result<PassOutput, PassError> {
        validate_registry(&input.source.terms)?;
        validate_goals(&input.source.goals)?;
        let mut state = input.clone();
        state.registry_validated = true;
        Ok(PassOutput { state })
    }
}

/// Proves every goal's governing references exist before goal compilation.
pub struct ResolveGoverningTermsPass {
    id: PassId,
}

impl ResolveGoverningTermsPass {
    fn new() -> Result<Self, blueprint_domain::IdentifierError> {
        Ok(Self {
            id: PassId::new("resolve-governing-terms")?,
        })
    }
}

impl CompilerPass for ResolveGoverningTermsPass {
    fn id(&self) -> &PassId {
        &self.id
    }

    fn execute(
        &self,
        input: &CompilationState,
        _context: &CompilerContext,
    ) -> Result<PassOutput, PassError> {
        if !input.registry_validated {
            return Err(PassError::MissingPrecondition {
                pass: self.id.clone(),
                required: "validated registry",
            });
        }
        let registry = input
            .source
            .terms
            .iter()
            .map(SemanticTerm::reference)
            .collect::<BTreeSet<_>>();
        for goal in &input.source.goals {
            for term in &goal.governing_terms {
                if !registry.contains(term) {
                    return Err(PassError::UnknownGoverningTerm {
                        goal: goal.id.clone(),
                        term_id: term.id.clone(),
                        term_version: term.version,
                    });
                }
            }
        }
        let mut state = input.clone();
        state.governing_terms_resolved = true;
        Ok(PassOutput { state })
    }
}

/// Resolves declared phrases, preserves holes, and derives readiness.
pub struct CompileGoalsPass {
    id: PassId,
}

impl CompileGoalsPass {
    fn new() -> Result<Self, blueprint_domain::IdentifierError> {
        Ok(Self {
            id: PassId::new("compile-goals")?,
        })
    }
}

impl CompilerPass for CompileGoalsPass {
    fn id(&self) -> &PassId {
        &self.id
    }

    fn execute(
        &self,
        input: &CompilationState,
        _context: &CompilerContext,
    ) -> Result<PassOutput, PassError> {
        if !input.governing_terms_resolved {
            return Err(PassError::MissingPrecondition {
                pass: self.id.clone(),
                required: "resolved governing terms",
            });
        }
        let registry = input
            .source
            .terms
            .iter()
            .map(SemanticTerm::reference)
            .collect::<BTreeSet<_>>();
        let mut compilations = Vec::with_capacity(input.source.goals.len());
        for goal in &input.source.goals {
            let governing = goal
                .governing_terms
                .iter()
                .cloned()
                .collect::<BTreeSet<_>>();
            let mut resolved_phrases = Vec::new();
            let mut semantic_holes = Vec::new();
            for phrase in &goal.decision_phrases {
                match &phrase.term {
                    None => semantic_holes.push(SemanticHole {
                        goal_id: goal.id.clone(),
                        phrase: phrase.phrase.clone(),
                        blocking: phrase.blocking,
                        reason: HoleReason::UnresolvedPhrase,
                    }),
                    Some(term) if !registry.contains(term) => {
                        semantic_holes.push(SemanticHole {
                            goal_id: goal.id.clone(),
                            phrase: phrase.phrase.clone(),
                            blocking: phrase.blocking,
                            reason: HoleReason::UnknownTermReference,
                        });
                    }
                    Some(term) if !governing.contains(term) => {
                        return Err(PassError::PhraseTermNotGoverning {
                            goal: goal.id.clone(),
                            phrase: phrase.phrase.clone(),
                            term_id: term.id.clone(),
                            term_version: term.version,
                        });
                    }
                    Some(term) => resolved_phrases.push(ResolvedPhrase {
                        phrase: phrase.phrase.clone(),
                        term: term.clone(),
                    }),
                }
            }
            let readiness = if semantic_holes.iter().any(|hole| hole.blocking) {
                GoalReadiness::BlockedByMeaning
            } else {
                GoalReadiness::ImplementationReady
            };
            let detected_holes =
                u64::try_from(semantic_holes.len()).map_err(|_| PassError::HoleCountOverflow {
                    goal: goal.id.clone(),
                })?;
            compilations.push(GoalCompilation {
                goal_id: goal.id.clone(),
                goal_version: goal.version,
                governing_terms: goal.governing_terms.clone(),
                resolved_phrases,
                semantic_holes,
                semantic_closure: SemanticClosure {
                    detected_holes,
                    inventory_status: SemanticInventoryStatus::Incomplete,
                    closure_claim: SemanticClosureClaim::Provisional,
                },
                readiness,
            });
        }
        let mut state = input.clone();
        state.goal_compilations = compilations;
        Ok(PassOutput { state })
    }
}

#[derive(Serialize)]
struct ArtifactPayload<'a> {
    schema_version: u32,
    compiler_version: &'a str,
    pass_order: &'a [PassId],
    terms: &'a [SemanticTerm],
    goals: &'a [GoalCompilation],
}

/// Canonical, provenance-bearing result of deterministic M0 compilation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CompilationArtifact {
    /// Artifact schema version.
    pub schema_version: u32,
    /// Compiler version included in artifact identity.
    pub compiler_version: String,
    /// Actual pass order observed during compilation.
    pub pass_order: Vec<PassId>,
    /// Sorted canonical semantic terms used as source.
    pub terms: Vec<SemanticTerm>,
    /// Sorted desired-outcome compilation results.
    pub goals: Vec<GoalCompilation>,
    /// Lowercase SHA-256 of the artifact payload excluding this field.
    pub artifact_hash: String,
}

/// Executes the fixed M0 pipeline and forms a deterministic artifact.
pub fn compile_project(
    mut source: ProjectSource,
    compiler_version: &str,
) -> Result<CompilationArtifact, EngineError> {
    if compiler_version.trim().is_empty() {
        return Err(EngineError::EmptyCompilerVersion);
    }
    canonicalize_source(&mut source);
    let context = CompilerContext {
        compiler_version: compiler_version.to_owned(),
    };
    let state = CompilerPipeline::m0()?.execute(CompilationState::new(source), &context)?;
    let payload = ArtifactPayload {
        schema_version: 1,
        compiler_version,
        pass_order: &state.completed_passes,
        terms: &state.source.terms,
        goals: &state.goal_compilations,
    };
    let payload_bytes = serde_json::to_vec(&payload)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    let artifact_hash = lowercase_hex(&Sha256::digest(payload_bytes));
    Ok(CompilationArtifact {
        schema_version: 1,
        compiler_version: compiler_version.to_owned(),
        pass_order: state.completed_passes,
        terms: state.source.terms,
        goals: state.goal_compilations,
        artifact_hash,
    })
}

fn canonicalize_source(source: &mut ProjectSource) {
    for term in &mut source.terms {
        for values in [
            &mut term.scope,
            &mut term.exclusions,
            &mut term.implications,
            &mut term.examples,
            &mut term.counterexamples,
        ] {
            values.sort();
        }
    }
    source
        .terms
        .sort_by(|left, right| (&left.id, left.version).cmp(&(&right.id, right.version)));
    for goal in &mut source.goals {
        goal.governing_terms.sort();
        goal.decision_phrases.sort_by(|left, right| {
            (&left.phrase, &left.term, left.blocking).cmp(&(
                &right.phrase,
                &right.term,
                right.blocking,
            ))
        });
    }
    source
        .goals
        .sort_by(|left, right| (&left.id, left.version).cmp(&(&right.id, right.version)));
}

/// Serializes an artifact as compact canonical JSON with one trailing newline.
pub fn canonical_artifact_bytes(artifact: &CompilationArtifact) -> Result<Vec<u8>, EngineError> {
    let mut bytes = serde_json::to_vec(artifact)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Compiles a deterministic read-only M10 workbench projection from
/// Git-backed semantic source and optional graph records.
pub fn compile_workbench_projection(
    source: ProjectSource,
    graph: Option<GraphState>,
    compiler_version: &str,
    active_milestone: &str,
) -> Result<WorkbenchProjection, EngineError> {
    compile_workbench_projection_with_loop(
        source,
        graph,
        None,
        Vec::new(),
        compiler_version,
        active_milestone,
    )
}

/// Compiles a workbench projection including optional authoritative loop and
/// authority-gated application evidence.
pub fn compile_workbench_projection_with_loop(
    source: ProjectSource,
    graph: Option<GraphState>,
    loop_state: Option<BuildLoopState>,
    application_evidence: Vec<WorkbenchApplicationEvidence>,
    compiler_version: &str,
    active_milestone: &str,
) -> Result<WorkbenchProjection, EngineError> {
    compile_workbench_projection_with_operations(
        source,
        graph,
        loop_state,
        application_evidence,
        Vec::new(),
        compiler_version,
        active_milestone,
    )
}

/// Compiles a workbench projection including retained proposal evaluations.
pub fn compile_workbench_projection_with_operations(
    source: ProjectSource,
    graph: Option<GraphState>,
    loop_state: Option<BuildLoopState>,
    mut application_evidence: Vec<WorkbenchApplicationEvidence>,
    mut operation_results: Vec<WorkbenchOperationResult>,
    compiler_version: &str,
    active_milestone: &str,
) -> Result<WorkbenchProjection, EngineError> {
    if active_milestone.trim().is_empty() {
        return Err(EngineError::InvalidLoopState {
            field: "active_milestone",
        });
    }
    let source_records = source.clone();
    let artifact = compile_project(source, compiler_version)?;
    let mut canonical_graph = graph;
    if let Some(graph) = &mut canonical_graph {
        graph.nodes.sort();
        graph.edges.sort();
    }
    application_evidence.sort_by(|left, right| {
        left.result
            .proposal
            .operation
            .cmp(&right.result.proposal.operation)
    });
    operation_results.sort_by(|left, right| left.proposal.operation.cmp(&right.proposal.operation));
    let mut projection = WorkbenchProjection {
        schema_version: 1,
        compiler_version: compiler_version.to_owned(),
        active_milestone: active_milestone.to_owned(),
        source: ProjectSource {
            terms: artifact.terms,
            goals: source_records.goals,
        },
        goal_compilations: artifact.goals,
        graph: canonical_graph,
        loop_state,
        application_evidence,
        operation_results,
        artifact_hash: String::new(),
    };
    for goal in &mut projection.source.goals {
        goal.governing_terms.sort();
        goal.decision_phrases.sort_by(|left, right| {
            (&left.phrase, &left.term, left.blocking).cmp(&(
                &right.phrase,
                &right.term,
                right.blocking,
            ))
        });
    }
    projection
        .source
        .goals
        .sort_by(|left, right| (&left.id, left.version).cmp(&(&right.id, right.version)));
    let payload = serde_json::to_vec(&projection)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    projection.artifact_hash = lowercase_hex(&Sha256::digest(payload));
    Ok(projection)
}

/// Serializes a workbench projection with a stable trailing newline.
pub fn canonical_workbench_projection_bytes(
    projection: &WorkbenchProjection,
) -> Result<Vec<u8>, EngineError> {
    let mut bytes = serde_json::to_vec(projection)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Evaluates a typed M10 mutation proposal without changing any state.
///
/// The result is always explicit: malformed or stale-bound proposals are
/// rejected with a stable reason, while accepted proposals only pass the pure
/// contract and still require a later authority-gated application step.
#[must_use]
pub fn evaluate_workbench_mutation(
    proposal: WorkbenchMutationProposal,
) -> WorkbenchOperationResult {
    let reason = if proposal.schema_version != 1 {
        Some("schema_version must equal 1".to_owned())
    } else if !valid_lowercase_hash(&proposal.source_artifact_hash) {
        Some("source_artifact_hash must be 64 lowercase hexadecimal characters".to_owned())
    } else if proposal.rationale.trim().is_empty() {
        Some("rationale must not be empty".to_owned())
    } else {
        match &proposal.mutation {
            WorkbenchMutation::SetActiveMilestone { milestone }
                if milestone.trim().is_empty() || milestone != milestone.trim() =>
            {
                Some("active milestone must be a non-empty trimmed value".to_owned())
            }
            WorkbenchMutation::SetActiveMilestone { .. }
            | WorkbenchMutation::SetObjectiveStatus { .. } => None,
        }
    };
    let disposition = if reason.is_some() {
        WorkbenchOperationDisposition::Rejected
    } else {
        WorkbenchOperationDisposition::Accepted
    };
    WorkbenchOperationResult {
        proposal,
        disposition,
        reason,
    }
}

/// Canonical hash of the authoritative persistent-loop state used as the
/// application precondition.
pub fn build_loop_state_hash(state: &BuildLoopState) -> Result<String, EngineError> {
    let mut canonical = state.clone();
    canonical
        .objectives
        .sort_by(|left, right| left.objective.cmp(&right.objective));
    canonical
        .executions
        .sort_by(|left, right| left.execution.cmp(&right.execution));
    let bytes = serde_json::to_vec(&canonical)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    Ok(lowercase_hex(&Sha256::digest(bytes)))
}

/// Applies one accepted M10 transition purely and returns explicit evidence.
///
/// No filesystem write occurs here. Callers may persist the returned state only
/// when `Some` is returned; every rejected branch returns `None` and a stable
/// reason, preserving the caller's authoritative bytes.
pub fn apply_workbench_mutation(
    state: &BuildLoopState,
    proposal: WorkbenchMutationProposal,
) -> Result<(Option<BuildLoopState>, WorkbenchApplicationEvidence), EngineError> {
    let pre_state_hash = build_loop_state_hash(state)?;
    let mut result = evaluate_workbench_mutation(proposal);
    let authoritative_path = ".blueprint/loop/state-v1.json".to_owned();
    if result.disposition == WorkbenchOperationDisposition::Accepted
        && result.proposal.source_artifact_hash != pre_state_hash
    {
        result.disposition = WorkbenchOperationDisposition::Rejected;
        result.reason =
            Some("source_artifact_hash does not match current authoritative state".to_owned());
    }
    if result.disposition == WorkbenchOperationDisposition::Rejected {
        return Ok((
            None,
            WorkbenchApplicationEvidence {
                result,
                pre_state_hash,
                post_state_hash: None,
                authoritative_path,
            },
        ));
    }

    let mut next = state.clone();
    let transition_error = match &result.proposal.mutation {
        WorkbenchMutation::SetActiveMilestone { milestone } => {
            if result.proposal.target != state.horizon {
                Some("target must equal the authoritative horizon".to_owned())
            } else if !milestone.starts_with("m10-") {
                Some("operation cannot activate a later milestone".to_owned())
            } else {
                next.active_milestone = milestone.clone();
                None
            }
        }
        WorkbenchMutation::SetObjectiveStatus { status } => {
            let Some(objective) = next
                .objectives
                .iter_mut()
                .find(|objective| objective.objective == result.proposal.target)
            else {
                return Ok(rejected_application(
                    result,
                    pre_state_hash,
                    "target objective was not found",
                ));
            };
            let allowed = matches!(
                (objective.status, status),
                (
                    blueprint_domain::ObjectiveStatus::Ready,
                    blueprint_domain::ObjectiveStatus::Packetized
                ) | (
                    blueprint_domain::ObjectiveStatus::Ready,
                    blueprint_domain::ObjectiveStatus::Stale
                ) | (
                    blueprint_domain::ObjectiveStatus::Packetized,
                    blueprint_domain::ObjectiveStatus::Stale
                )
            );
            if !allowed {
                Some("objective lifecycle transition is not permitted".to_owned())
            } else {
                objective.status = *status;
                None
            }
        }
    };
    if let Some(reason) = transition_error {
        return Ok(rejected_application(result, pre_state_hash, &reason));
    }
    let post_state_hash = build_loop_state_hash(&next)?;
    Ok((
        Some(next),
        WorkbenchApplicationEvidence {
            result,
            pre_state_hash,
            post_state_hash: Some(post_state_hash),
            authoritative_path,
        },
    ))
}

fn rejected_application(
    mut result: WorkbenchOperationResult,
    pre_state_hash: String,
    reason: &str,
) -> (Option<BuildLoopState>, WorkbenchApplicationEvidence) {
    result.disposition = WorkbenchOperationDisposition::Rejected;
    result.reason = Some(reason.to_owned());
    (
        None,
        WorkbenchApplicationEvidence {
            result,
            pre_state_hash,
            post_state_hash: None,
            authoritative_path: ".blueprint/loop/state-v1.json".to_owned(),
        },
    )
}

fn valid_lowercase_hash(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

/// Validates the bounded M6 objective contract before packetization.
pub fn validate_build_objective(objective: &BuildObjective) -> Result<(), EngineError> {
    if objective.objective.id.as_str().trim().is_empty() {
        return Err(EngineError::InvalidActionContract { field: "objective" });
    }
    if objective.proof_obligations.is_empty() || objective.dependency_closure.is_empty() {
        return Err(EngineError::InvalidActionContract {
            field: "dependency_closure",
        });
    }
    if objective.expected_repository_delta.is_empty()
        || objective.completion_evidence.is_empty()
        || objective.priority.trim().is_empty()
        || objective.risk.trim().is_empty()
    {
        return Err(EngineError::InvalidActionContract {
            field: "completion_evidence",
        });
    }
    Ok(())
}

/// Validates the first compiler-core resolution packet before canonicalization.
///
/// This pass deliberately does not select a provider or make a human-authority
/// decision. It only enforces boundedness, candidate traceability, and stable
/// serialization inputs.
pub fn validate_resolution_packet(packet: &ResolutionPacket) -> Result<(), EngineError> {
    if packet.why_it_matters.trim().is_empty() {
        return Err(EngineError::InvalidResolutionPacket(
            "why_it_matters is empty",
        ));
    }
    if packet.budget.max_tokens == 0
        || packet.budget.max_wall_clock_seconds == 0
        || packet.budget.max_tool_calls == 0
    {
        return Err(EngineError::InvalidResolutionPacket(
            "resolution budget must be positive",
        ));
    }
    if packet.compute_consumed.max_tokens > packet.budget.max_tokens
        || packet.compute_consumed.max_wall_clock_seconds > packet.budget.max_wall_clock_seconds
        || packet.compute_consumed.max_tool_calls > packet.budget.max_tool_calls
        || packet.compute_consumed.max_external_cost_minor > packet.budget.max_external_cost_minor
    {
        return Err(EngineError::InvalidResolutionPacket(
            "compute consumed exceeds resolution budget",
        ));
    }
    if let Some(recommended) = &packet.recommended_resolution
        && !packet.candidate_resolutions.contains(recommended)
    {
        return Err(EngineError::InvalidResolutionPacket(
            "recommendation is not one of the candidates",
        ));
    }
    let expected_stops = resolution_budget_stops(packet);
    if packet.stopped_dimensions != expected_stops {
        return Err(EngineError::InvalidResolutionPacket(
            "stopped dimensions do not match consumed budget",
        ));
    }
    match packet.disposition {
        ResolutionDisposition::Recommended => {
            if packet.recommended_resolution.is_none() || !packet.stopped_dimensions.is_empty() {
                return Err(EngineError::InvalidResolutionPacket(
                    "recommended packet lacks recommendation or exceeded budget",
                ));
            }
            if packet.escalation_requirement.is_some() {
                return Err(EngineError::InvalidResolutionPacket(
                    "recommended packet cannot retain escalation requirement",
                ));
            }
        }
        ResolutionDisposition::BudgetStopped => {
            if packet.stopped_dimensions.is_empty() || packet.recommended_resolution.is_some() {
                return Err(EngineError::InvalidResolutionPacket(
                    "budget-stopped packet must stop without recommendation",
                ));
            }
        }
        ResolutionDisposition::Escalated => {
            if packet.recommended_resolution.is_some()
                || packet
                    .escalation_requirement
                    .as_ref()
                    .is_none_or(|requirement| requirement.trim().is_empty())
            {
                return Err(EngineError::InvalidResolutionPacket(
                    "escalated packet lacks required next input or retains recommendation",
                ));
            }
        }
    }
    Ok(())
}

/// Returns every resource dimension that exactly exhausted one packet budget.
pub fn resolution_budget_stops(packet: &ResolutionPacket) -> Vec<ResolutionBudgetDimension> {
    let mut stops = Vec::new();
    if packet.compute_consumed.max_tokens == packet.budget.max_tokens {
        stops.push(ResolutionBudgetDimension::Tokens);
    }
    if packet.compute_consumed.max_wall_clock_seconds == packet.budget.max_wall_clock_seconds {
        stops.push(ResolutionBudgetDimension::WallClock);
    }
    if packet.compute_consumed.max_tool_calls == packet.budget.max_tool_calls {
        stops.push(ResolutionBudgetDimension::ToolCalls);
    }
    if packet.budget.max_external_cost_minor > 0
        && packet.compute_consumed.max_external_cost_minor == packet.budget.max_external_cost_minor
    {
        stops.push(ResolutionBudgetDimension::ExternalCost);
    }
    stops
}

/// Validates that a packet names exactly the dependency cone of its authoritative root.
pub fn validate_resolution_packet_dependency_cone(
    packet: &ResolutionPacket,
    graph: &GraphState,
) -> Result<(), EngineError> {
    validate_resolution_packet(packet)?;
    let expected = dependency_cone(graph, &packet.dependency_root)?;
    if packet.affected_dependency_cone != expected {
        return Err(EngineError::InvalidResolutionPacket(
            "affected dependency cone differs from authoritative graph traversal",
        ));
    }
    Ok(())
}

/// Canonically serializes one graph-validated ResolutionPacket for Git-backed persistence.
pub fn canonical_resolution_packet_bytes(
    packet: &ResolutionPacket,
    graph: &GraphState,
) -> Result<Vec<u8>, EngineError> {
    validate_resolution_packet_dependency_cone(packet, graph)?;
    let mut canonical = packet.clone();
    canonical.evidence_sought.sort();
    canonical.evidence_sought.dedup();
    canonical.evidence_obtained.sort();
    canonical.evidence_obtained.dedup();
    canonical.candidate_resolutions.sort();
    canonical.candidate_resolutions.dedup();
    canonical.counterexamples.sort();
    canonical.counterexamples.dedup();
    canonical.consequences.sort();
    canonical.consequences.dedup();
    canonical.unresolved_uncertainty.sort();
    canonical.unresolved_uncertainty.dedup();
    canonical.stopped_dimensions.sort();
    canonical.stopped_dimensions.dedup();
    let mut bytes = serde_json::to_vec(&canonical)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Validates a context-bearing intent frame before it can drive a compiler
/// objective. Discourse metadata never substitutes for the required proof.
pub fn validate_intent_frame(frame: &IntentFrame) -> Result<(), EngineError> {
    if frame.source.source_id.trim().is_empty() || frame.source.context_id.trim().is_empty() {
        return Err(EngineError::InvalidIntentFrame(
            "source reference contains an empty identifier",
        ));
    }
    if frame.source_text.trim().is_empty() {
        return Err(EngineError::InvalidIntentFrame("source_text is empty"));
    }
    if frame.target_capability.trim().is_empty() {
        return Err(EngineError::InvalidIntentFrame(
            "target_capability is empty",
        ));
    }
    if frame
        .proof_obligations
        .iter()
        .any(|obligation| obligation.trim().is_empty())
    {
        return Err(EngineError::InvalidIntentFrame(
            "proof_obligations contains an empty entry",
        ));
    }
    if !matches!(
        frame.proof_requirement,
        blueprint_domain::IntentProofRequirement::None
    ) && frame.proof_obligations.is_empty()
    {
        return Err(EngineError::InvalidIntentFrame(
            "proof requirement has no obligations",
        ));
    }
    match &frame.lineage {
        IntentLineage::Root => {}
        IntentLineage::RespondsTo { prior_frame } => {
            if prior_frame == &frame.id {
                return Err(EngineError::InvalidIntentFrame(
                    "response reference cannot name the frame itself",
                ));
            }
        }
        IntentLineage::Supersedes { prior_frame, .. } => {
            if prior_frame == &frame.id {
                return Err(EngineError::InvalidIntentFrame(
                    "supersedes reference cannot name the frame itself",
                ));
            }
            if !matches!(
                frame.speech_act,
                blueprint_domain::IntentSpeechAct::Correction
            ) || !matches!(
                frame.scope_change,
                blueprint_domain::IntentScopeChange::Supersede
            ) {
                return Err(EngineError::InvalidIntentFrame(
                    "supersedes lineage requires a correcting superseding frame",
                ));
            }
        }
    }
    Ok(())
}

/// Validates a closed, authoritative lineage set before one frame can affect
/// compiled state. Every non-root reference must name another frame in the
/// same supplied set; transcript position is never used as an implicit link.
pub fn validate_intent_frame_set(frames: &[IntentFrame]) -> Result<(), EngineError> {
    let mut frames_by_id = BTreeMap::new();
    for frame in frames {
        validate_intent_frame(frame)?;
        if frames_by_id.insert(frame.id.clone(), frame).is_some() {
            return Err(EngineError::InvalidIntentFrame("duplicate frame identity"));
        }
    }
    for frame in frames {
        let prior = match &frame.lineage {
            IntentLineage::Root => None,
            IntentLineage::RespondsTo { prior_frame }
            | IntentLineage::Supersedes { prior_frame, .. } => Some(prior_frame),
        };
        if let Some(prior) = prior
            && !frames_by_id.contains_key(prior)
        {
            return Err(EngineError::UnknownIntentFrame(prior.clone()));
        }
    }
    Ok(())
}

/// Observable result of applying one valid correction to the compiled graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IntentCorrectionInvalidation {
    /// Correcting frame that caused the transition.
    pub correction: IntentFrameId,
    /// Prior frame explicitly superseded by that correction.
    pub superseded_frame: IntentFrameId,
    /// Exact M1 invalidation result rooted at the declared compiled dependency.
    pub invalidation: InvalidationResult,
}

/// Applies correction semantics without inferring a graph root. A response
/// cannot invalidate state; only a validated superseding correction can do so.
pub fn invalidate_intent_correction(
    frames: &[IntentFrame],
    correction_id: &IntentFrameId,
    graph: &GraphState,
) -> Result<IntentCorrectionInvalidation, EngineError> {
    validate_intent_frame_set(frames)?;
    let correction = frames
        .iter()
        .find(|frame| &frame.id == correction_id)
        .ok_or_else(|| EngineError::UnknownIntentFrame(correction_id.clone()))?;
    let IntentLineage::Supersedes {
        prior_frame,
        invalidation_root,
    } = &correction.lineage
    else {
        return Err(EngineError::NotIntentCorrection(correction.id.clone()));
    };
    Ok(IntentCorrectionInvalidation {
        correction: correction.id.clone(),
        superseded_frame: prior_frame.clone(),
        invalidation: invalidate_transitively(graph, invalidation_root)?,
    })
}

/// Rejects stale dependent objectives before they can drive a new compilation.
/// This named boundary prevents callers from bypassing the M1 target gate when
/// processing correction invalidation.
pub fn validate_intent_objective_targets(
    graph: &GraphState,
    targets: &[NodeRef],
) -> Result<(), EngineError> {
    validate_compilation_targets(graph, targets)
}

/// Compiles a fully segmented controlled source without pretending to discover
/// unsegmented natural-language decisions. Segment concatenation is the exact
/// source text, so non-empty ordered segments prove coverage by construction.
pub fn compile_controlled_goal_source(
    source: &ControlledGoalSource,
    registered_terms: &[TermRef],
) -> Result<ControlledGoalCompilation, EngineError> {
    if source.segments.is_empty() {
        return Err(EngineError::InvalidControlledGoalSource(
            "inventory contains no segments",
        ));
    }
    let registry = registered_terms.iter().cloned().collect::<BTreeSet<_>>();
    let mut source_text = String::new();
    let mut resolved_phrases = Vec::new();
    let mut semantic_holes = Vec::new();
    let mut claim_admissions = Vec::new();
    let mut blocked_by_meaning = false;
    let mut blocked_by_evidence = false;

    for (index, segment) in source.segments.iter().enumerate() {
        if segment.text.is_empty() {
            return Err(EngineError::InvalidControlledGoalSource(
                "inventory contains an empty segment",
            ));
        }
        source_text.push_str(&segment.text);
        let segment_index = u64::try_from(index).map_err(|_| {
            EngineError::InvalidControlledGoalSource("segment index exceeds artifact schema")
        })?;
        let (blocking, term, claim_evidence) = match &segment.kind {
            ControlledSourceSegmentKind::Context => continue,
            ControlledSourceSegmentKind::Decision { blocking, term } => (*blocking, term, None),
            ControlledSourceSegmentKind::Claim {
                blocking,
                term,
                evidence,
            } => (*blocking, term, Some(*evidence)),
        };
        let hole_reason = match term {
            None => Some(HoleReason::UnresolvedPhrase),
            Some(term) if !registry.contains(term) => Some(HoleReason::UnknownTermReference),
            Some(term) => {
                resolved_phrases.push(ResolvedPhrase {
                    phrase: segment.text.clone(),
                    term: term.clone(),
                });
                None
            }
        };
        if let Some(reason) = hole_reason {
            semantic_holes.push(SemanticHole {
                goal_id: source.id.clone(),
                phrase: segment.text.clone(),
                blocking,
                reason,
            });
            blocked_by_meaning |= blocking;
            if claim_evidence.is_some() {
                claim_admissions.push(ControlledClaimAdmission {
                    segment_index,
                    claim: segment.text.clone(),
                    blocking,
                    disposition: ClaimAdmissionDisposition::UnresolvedMeaning,
                });
            }
            continue;
        }
        if let Some(evidence) = claim_evidence {
            let disposition = match evidence {
                ClaimEvidenceState::Qualifying => ClaimAdmissionDisposition::Accepted,
                ClaimEvidenceState::Missing if blocking => {
                    blocked_by_evidence = true;
                    ClaimAdmissionDisposition::Rejected
                }
                ClaimEvidenceState::Missing => ClaimAdmissionDisposition::Downgraded,
            };
            claim_admissions.push(ControlledClaimAdmission {
                segment_index,
                claim: segment.text.clone(),
                blocking,
                disposition,
            });
        }
    }

    let detected_holes = u64::try_from(semantic_holes.len()).map_err(|_| {
        EngineError::InvalidControlledGoalSource("semantic-hole count exceeds artifact schema")
    })?;
    let readiness = if blocked_by_meaning {
        ControlledGoalReadiness::BlockedByMeaning
    } else if blocked_by_evidence {
        ControlledGoalReadiness::BlockedByEvidence
    } else {
        ControlledGoalReadiness::Ready
    };
    Ok(ControlledGoalCompilation {
        goal_id: source.id.clone(),
        goal_version: source.version,
        source_text,
        resolved_phrases,
        semantic_holes,
        claim_admissions,
        semantic_closure: SemanticClosure {
            detected_holes,
            inventory_status: SemanticInventoryStatus::Complete,
            closure_claim: if detected_holes == 0 {
                SemanticClosureClaim::Closed
            } else {
                SemanticClosureClaim::Provisional
            },
        },
        readiness,
    })
}

/// Produces canonical bytes for a complete controlled-source compilation.
pub fn canonical_controlled_goal_compilation_bytes(
    compilation: &ControlledGoalCompilation,
) -> Result<Vec<u8>, EngineError> {
    let mut bytes = serde_json::to_vec(compilation)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Qualifies one supplied evidence record before its claim can control compilation.
pub fn qualify_evidence(
    requirement: &ClaimEvidenceRequirement,
    evidence: &QualifiedEvidenceRecord,
) -> Result<EvidenceQualification, EngineError> {
    if requirement.claim.trim().is_empty() {
        return Err(EngineError::InvalidQualifiedEvidence("claim is empty"));
    }
    if evidence.statement.trim().is_empty() {
        return Err(EngineError::InvalidQualifiedEvidence("statement is empty"));
    }
    let mut failures = Vec::new();
    if evidence.source.trim().is_empty() {
        failures.push(EvidenceQualificationFailure::MissingProvenance);
    }
    if evidence.authority < requirement.minimum_authority {
        failures.push(EvidenceQualificationFailure::InsufficientAuthority);
    }
    if evidence.freshness < requirement.minimum_freshness {
        failures.push(EvidenceQualificationFailure::InsufficientFreshness);
    }
    if evidence.reliability < requirement.minimum_reliability {
        failures.push(EvidenceQualificationFailure::InsufficientReliability);
    }
    if requirement.observation_requirement == ObservationRequirement::ObservedOnly
        && evidence.observation == EvidenceObservationState::Inferred
    {
        failures.push(EvidenceQualificationFailure::ObservationStateMismatch);
    }
    failures.sort();
    Ok(EvidenceQualification {
        claim: requirement.claim.clone(),
        evidence: evidence.id.clone(),
        admitted: failures.is_empty(),
        failures,
    })
}

/// Verifies one bounded novel-claim lifecycle without treating a prior as evidence.
pub fn verify_novel_claim(
    lifecycle: &NovelClaimLifecycle,
) -> Result<NovelClaimDisposition, EngineError> {
    if lifecycle.hypothesis.trim().is_empty()
        || lifecycle.predicted_observation.trim().is_empty()
        || lifecycle.falsification_condition.trim().is_empty()
    {
        return Err(EngineError::InvalidNovelClaimLifecycle(
            "hypothesis controls are incomplete",
        ));
    }
    if lifecycle.experiment_id.trim().is_empty()
        || lifecycle.observation_experiment_id.trim().is_empty()
        || lifecycle.experiment.permitted_actions.is_empty()
        || lifecycle
            .experiment
            .permitted_actions
            .iter()
            .any(|action| action.trim().is_empty())
        || lifecycle.experiment.resource_limit.trim().is_empty()
        || lifecycle.experiment.observation_rule.trim().is_empty()
        || lifecycle.experiment.stop_condition.trim().is_empty()
    {
        return Err(EngineError::InvalidNovelClaimLifecycle(
            "bounded experiment controls are incomplete",
        ));
    }
    if lifecycle.experiment_id != lifecycle.observation_experiment_id {
        return Err(EngineError::InvalidNovelClaimLifecycle(
            "observation provenance does not reference the bounded experiment",
        ));
    }
    match lifecycle.observation {
        blueprint_domain::ExperimentObservation::MatchesPrediction => {
            Ok(NovelClaimDisposition::Accepted)
        }
        blueprint_domain::ExperimentObservation::Falsifies => Ok(NovelClaimDisposition::Rejected),
        blueprint_domain::ExperimentObservation::Inconclusive => lifecycle
            .escalation_requirement
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .map(|_| NovelClaimDisposition::Escalated)
            .ok_or(EngineError::InvalidNovelClaimLifecycle(
                "inconclusive result lacks escalation requirement",
            )),
    }
}

/// Produces deterministic bytes for an accepted intent frame.
pub fn canonical_intent_frame_bytes(frame: &IntentFrame) -> Result<Vec<u8>, EngineError> {
    validate_intent_frame(frame)?;
    let mut canonical = frame.clone();
    canonical.proof_obligations.sort();
    let mut bytes = serde_json::to_vec(&canonical)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Validates and canonically serializes an immutable M6 action packet.
pub fn canonical_action_packet_bytes(packet: &ActionPacket) -> Result<Vec<u8>, EngineError> {
    if packet.allowed_paths.is_empty()
        || packet.required_commands.is_empty()
        || packet.execution_budget.trim().is_empty()
        || packet.source_artifact_hash.trim().is_empty()
    {
        return Err(EngineError::InvalidActionContract {
            field: "action_packet",
        });
    }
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
    let mut bytes = serde_json::to_vec(&canonical)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Inputs that are not derived from a build objective when compiling a packet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ActionPacketInput {
    /// Immutable packet identity.
    pub packet: NodeRef,
    /// Governing semantic terms.
    pub governing_terms: Vec<TermRef>,
    /// Paths Codex may change.
    pub allowed_paths: Vec<String>,
    /// Paths Codex must not change.
    pub forbidden_paths: Vec<String>,
    /// Required interfaces.
    pub required_interfaces: Vec<String>,
    /// Required invariants.
    pub invariants: Vec<String>,
    /// Explicit non-goals.
    pub non_goals: Vec<String>,
    /// Required commands.
    pub required_commands: Vec<String>,
    /// Independent acceptance tests.
    pub acceptance_tests: Vec<String>,
    /// Known non-blocking holes.
    pub known_holes: Vec<String>,
    /// Finite future execution budget.
    pub execution_budget: String,
    /// Source artifact hash binding the packet.
    pub source_artifact_hash: String,
}

/// Compiles one immutable action packet from a validated build objective.
pub fn compile_action_packet(
    objective: &BuildObjective,
    input: ActionPacketInput,
) -> Result<ActionPacket, EngineError> {
    validate_build_objective(objective)?;
    if input.governing_terms.is_empty() {
        return Err(EngineError::InvalidActionContract {
            field: "governing_terms",
        });
    }
    let packet = ActionPacket {
        packet: input.packet,
        objective: objective.objective.clone(),
        governing_terms: input.governing_terms,
        requirements: objective.proof_obligations.clone(),
        decisions: objective.decisions.clone(),
        affected_architecture: objective.architecture_change.clone(),
        allowed_paths: input.allowed_paths,
        forbidden_paths: input.forbidden_paths,
        required_interfaces: input.required_interfaces,
        invariants: input.invariants,
        non_goals: input.non_goals,
        required_commands: input.required_commands,
        acceptance_tests: input.acceptance_tests,
        known_holes: input.known_holes,
        execution_budget: input.execution_budget,
        reversibility: objective.reversibility,
        source_artifact_hash: input.source_artifact_hash,
    };
    let _ = canonical_action_packet_bytes(&packet)?;
    Ok(packet)
}

/// Selects the highest-priority current objective without bypassing stop state.
pub fn select_ready_objective(state: &BuildLoopState) -> Result<LoopDecision, EngineError> {
    if state.horizon.id.as_str().trim().is_empty() {
        return Err(EngineError::InvalidLoopState { field: "horizon" });
    }
    if state.active_milestone.trim().is_empty() {
        return Err(EngineError::InvalidLoopState {
            field: "active_milestone",
        });
    }
    if let Some(reason) = state.stop_reason {
        return Ok(LoopDecision::Stop { reason });
    }
    let mut ready = state
        .objectives
        .iter()
        .filter(|objective| objective.status == blueprint_domain::ObjectiveStatus::Ready)
        .filter(|objective| objective.risk != "blocked")
        .collect::<Vec<_>>();
    ready.sort_by(|left, right| {
        (&right.priority, &left.objective).cmp(&(&left.priority, &right.objective))
    });
    Ok(ready.first().map_or(
        LoopDecision::Stop {
            reason: LoopStopReason::NoReadyObjective,
        },
        |objective| LoopDecision::Continue {
            objective: objective.objective.clone(),
        },
    ))
}

/// Captures the exact next loop decision before interruption can occur.
pub fn prepare_continuation(
    state: &BuildLoopState,
    cycle_id: String,
) -> Result<ContinuationRecord, EngineError> {
    if cycle_id.trim().is_empty() {
        return Err(EngineError::InvalidContinuationRecord("cycle ID is empty"));
    }
    Ok(ContinuationRecord {
        cycle_id,
        pre_state_hash: build_loop_state_hash(state)?,
        decision: select_ready_objective(state)?,
        status: ContinuationStatus::Pending,
    })
}

/// Revalidates and consumes one continuation record without applying any work.
pub fn resume_continuation(
    state: &BuildLoopState,
    record: &ContinuationRecord,
) -> Result<(LoopDecision, ContinuationRecord), EngineError> {
    if record.cycle_id.trim().is_empty() || record.pre_state_hash.trim().is_empty() {
        return Err(EngineError::InvalidContinuationRecord(
            "cycle ID or pre-state hash is empty",
        ));
    }
    if record.status != ContinuationStatus::Pending {
        return Err(EngineError::InvalidContinuationRecord(
            "continuation record has already been consumed",
        ));
    }
    if record.pre_state_hash != build_loop_state_hash(state)? {
        return Err(EngineError::InvalidContinuationRecord(
            "continuation pre-state hash is stale",
        ));
    }
    let current = select_ready_objective(state)?;
    if record.decision != current {
        return Err(EngineError::InvalidContinuationRecord(
            "continuation decision differs from current selection",
        ));
    }
    let mut consumed = record.clone();
    consumed.status = ContinuationStatus::Consumed;
    Ok((current, consumed))
}

/// Canonically serializes one continuation record for Git-backed restart state.
pub fn canonical_continuation_record_bytes(
    record: &ContinuationRecord,
) -> Result<Vec<u8>, EngineError> {
    if record.cycle_id.trim().is_empty() || record.pre_state_hash.trim().is_empty() {
        return Err(EngineError::InvalidContinuationRecord(
            "cycle ID or pre-state hash is empty",
        ));
    }
    let mut bytes = serde_json::to_vec(record)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Compiles one failed bounded execution into a repair objective limited to its packet closure.
pub fn compile_bounded_repair_objective(
    record: &ExecutionRecord,
    packet: &ActionPacket,
    repair: NodeRef,
) -> Result<BuildObjective, EngineError> {
    blueprint_validation::validate_execution_record(record)?;
    let Some(failure_class) = record.failure_class else {
        return Err(EngineError::InvalidActionContract {
            field: "failed_execution_record",
        });
    };
    if !matches!(
        record.status,
        ExecutionStatus::Rejected | ExecutionStatus::RepairRequired
    ) || !record
        .validations
        .iter()
        .any(|validation| !validation.passed)
    {
        return Err(EngineError::InvalidActionContract {
            field: "failed_execution_record",
        });
    }
    if record.packet != packet.packet {
        return Err(EngineError::InvalidActionContract {
            field: "execution_packet",
        });
    }
    canonical_action_packet_bytes(packet)?;
    let objective = BuildObjective {
        objective: repair,
        source_outcome: packet.objective.clone(),
        proof_obligations: packet.requirements.clone(),
        decisions: packet.decisions.clone(),
        architecture_change: packet.affected_architecture.clone(),
        dependency_closure: packet.requirements.clone(),
        expected_repository_delta: packet.allowed_paths.clone(),
        completion_evidence: packet.required_commands.clone(),
        reversibility: packet.reversibility,
        priority: "bounded-repair".to_owned(),
        risk: format!("classified-{failure_class:?}"),
        status: blueprint_domain::ObjectiveStatus::Ready,
    };
    validate_build_objective(&objective)?;
    Ok(objective)
}

/// Compares candidate bytes against a frozen corpus without allowing the
/// candidate to rewrite expected hashes.
pub fn compare_frozen_corpus(
    manifest: &FrozenCorpusManifest,
    candidate_compiler: &str,
    candidate_entries: &[(NodeRef, Vec<u8>)],
) -> DifferentialReport {
    let mut differences = Vec::new();
    let expected = manifest
        .entries
        .iter()
        .map(|entry| entry.artifact.clone())
        .collect::<BTreeSet<_>>();
    for entry in &manifest.entries {
        let candidate = candidate_entries
            .iter()
            .find(|(artifact, _)| artifact == &entry.artifact);
        let Some((_, bytes)) = candidate else {
            differences.push(DifferentialDifference {
                artifact: entry.artifact.clone(),
                trusted_sha256: entry.sha256.clone(),
                candidate_sha256: String::new(),
                classification: "missing_candidate_artifact".to_owned(),
            });
            continue;
        };
        let candidate_sha256 = lowercase_hex(&Sha256::digest(bytes));
        if candidate_sha256 != entry.sha256 {
            differences.push(DifferentialDifference {
                artifact: entry.artifact.clone(),
                trusted_sha256: entry.sha256.clone(),
                candidate_sha256,
                classification: "output_difference_requires_review".to_owned(),
            });
        }
    }
    let mut seen = BTreeSet::new();
    for (artifact, _) in candidate_entries {
        let classification = if !expected.contains(artifact) {
            Some("unexpected_candidate_artifact")
        } else if !seen.insert(artifact.clone()) {
            Some("duplicate_candidate_artifact")
        } else {
            None
        };
        if let Some(classification) = classification {
            differences.push(DifferentialDifference {
                artifact: artifact.clone(),
                trusted_sha256: String::new(),
                candidate_sha256: String::new(),
                classification: classification.to_owned(),
            });
        }
    }
    differences.sort_by(|left, right| left.artifact.cmp(&right.artifact));
    DifferentialReport {
        trusted_compiler: manifest.trusted_compiler.clone(),
        candidate_compiler: candidate_compiler.to_owned(),
        eligible_for_review: differences.is_empty(),
        differences,
    }
}

/// Typed failures for the version-independent trusted-validator bridge.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum TrustedValidatorError {
    /// The bridge schema is not supported.
    #[error("unsupported trusted validator schema version `{0}`")]
    SchemaVersion(u32),
    /// A required bridge field is empty.
    #[error("trusted validator field `{0}` must not be empty")]
    EmptyField(&'static str),
    /// The report does not belong to the trusted manifest.
    #[error("trusted validator compiler identities do not match")]
    CompilerMismatch,
    /// The bridge is bound to a different frozen manifest.
    #[error("trusted validator manifest hash does not match")]
    ManifestMismatch,
    /// The canonical difference list is not ordered.
    #[error("trusted validator differences are not canonical")]
    NonCanonicalDifferences,
    /// The artifact hash does not bind the canonical bridge payload.
    #[error("trusted validator artifact hash does not match")]
    ArtifactHashMismatch,
    /// The frozen corpus itself is invalid.
    #[error(transparent)]
    Corpus(#[from] CorpusValidationError),
    /// Canonical serialization failed.
    #[error("trusted validator serialization failed")]
    Serialization,
}

fn trusted_validator_hash(
    artifact: &TrustedValidatorArtifact,
) -> Result<String, TrustedValidatorError> {
    let mut payload = artifact.clone();
    payload.artifact_hash.clear();
    payload
        .differences
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let bytes = serde_json::to_vec(&payload).map_err(|_| TrustedValidatorError::Serialization)?;
    Ok(lowercase_hex(&Sha256::digest(bytes)))
}

/// Compiles the stable validator artifact consumed by trusted M8-compatible
/// tooling. Candidate output never changes the trusted manifest.
pub fn compile_trusted_validator_artifact(
    manifest: &FrozenCorpusManifest,
    report: &DifferentialReport,
) -> Result<TrustedValidatorArtifact, TrustedValidatorError> {
    validate_frozen_corpus_manifest(manifest)?;
    if report.trusted_compiler != manifest.trusted_compiler {
        return Err(TrustedValidatorError::CompilerMismatch);
    }
    if manifest.manifest_hash.is_empty() {
        return Err(TrustedValidatorError::EmptyField("manifest_hash"));
    }
    let mut artifact = TrustedValidatorArtifact {
        schema_version: 1,
        trusted_compiler: report.trusted_compiler.clone(),
        candidate_compiler: report.candidate_compiler.clone(),
        corpus_manifest_hash: manifest.manifest_hash.clone(),
        differences: report.differences.clone(),
        eligible_for_review: report.eligible_for_review,
        artifact_hash: String::new(),
    };
    artifact
        .differences
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    artifact.artifact_hash = trusted_validator_hash(&artifact)?;
    validate_trusted_validator_artifact(manifest, &artifact)?;
    Ok(artifact)
}

/// Validates a bridge artifact without consulting candidate compiler code.
pub fn validate_trusted_validator_artifact(
    manifest: &FrozenCorpusManifest,
    artifact: &TrustedValidatorArtifact,
) -> Result<(), TrustedValidatorError> {
    validate_frozen_corpus_manifest(manifest)?;
    if artifact.schema_version != 1 {
        return Err(TrustedValidatorError::SchemaVersion(
            artifact.schema_version,
        ));
    }
    for (field, value) in [
        ("trusted_compiler", &artifact.trusted_compiler),
        ("candidate_compiler", &artifact.candidate_compiler),
        ("corpus_manifest_hash", &artifact.corpus_manifest_hash),
        ("artifact_hash", &artifact.artifact_hash),
    ] {
        if value.trim().is_empty() {
            return Err(TrustedValidatorError::EmptyField(field));
        }
    }
    if artifact.trusted_compiler != manifest.trusted_compiler
        || artifact.corpus_manifest_hash != manifest.manifest_hash
    {
        return Err(TrustedValidatorError::ManifestMismatch);
    }
    let mut canonical = artifact.differences.clone();
    canonical.sort_by(|left, right| left.artifact.cmp(&right.artifact));
    if canonical != artifact.differences {
        return Err(TrustedValidatorError::NonCanonicalDifferences);
    }
    if trusted_validator_hash(artifact)? != artifact.artifact_hash {
        return Err(TrustedValidatorError::ArtifactHashMismatch);
    }
    Ok(())
}

/// Typed validation failures for a frozen historical corpus manifest.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum CorpusValidationError {
    /// The manifest schema is not the supported version.
    #[error("unsupported frozen corpus schema version `{0}`")]
    SchemaVersion(u32),
    /// A required manifest identity is empty.
    #[error("frozen corpus field `{0}` must not be empty")]
    EmptyField(&'static str),
    /// An artifact occurs more than once in the corpus.
    #[error("frozen corpus contains duplicate artifact `{0}`")]
    DuplicateArtifact(NodeRef),
    /// An artifact digest is not a lowercase SHA-256 value.
    #[error("frozen corpus artifact `{artifact}` has invalid SHA-256 `{sha256}`")]
    InvalidDigest { artifact: NodeRef, sha256: String },
    /// The manifest digest does not bind the canonical entry payload.
    #[error("frozen corpus manifest hash does not match canonical entries")]
    ManifestHashMismatch,
}

/// Builds a deterministic frozen corpus manifest from trusted artifact bytes.
/// The caller supplies the trusted release identity and Git-backed source path
/// for each artifact; candidate output cannot rewrite these expectations.
pub fn build_frozen_corpus_manifest(
    trusted_compiler: &str,
    entries: &[(NodeRef, String, Vec<u8>)],
) -> Result<FrozenCorpusManifest, CorpusValidationError> {
    let mut manifest = FrozenCorpusManifest {
        schema_version: 1,
        trusted_compiler: trusted_compiler.to_owned(),
        entries: entries
            .iter()
            .map(|(artifact, source, bytes)| blueprint_domain::CorpusEntry {
                artifact: artifact.clone(),
                source: source.clone(),
                sha256: lowercase_hex(&Sha256::digest(bytes)),
            })
            .collect(),
        manifest_hash: String::new(),
    };
    manifest
        .entries
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let bytes =
        serde_json::to_vec(&manifest).map_err(|_| CorpusValidationError::ManifestHashMismatch)?;
    manifest.manifest_hash = lowercase_hex(&Sha256::digest(bytes));
    validate_frozen_corpus_manifest(&manifest)?;
    Ok(manifest)
}

/// Validates corpus identity, uniqueness, digest shape, and manifest binding.
pub fn validate_frozen_corpus_manifest(
    manifest: &FrozenCorpusManifest,
) -> Result<(), CorpusValidationError> {
    if manifest.schema_version != 1 {
        return Err(CorpusValidationError::SchemaVersion(
            manifest.schema_version,
        ));
    }
    if manifest.trusted_compiler.trim().is_empty() {
        return Err(CorpusValidationError::EmptyField("trusted_compiler"));
    }
    if manifest.entries.is_empty() {
        return Err(CorpusValidationError::EmptyField("entries"));
    }
    let mut artifacts = BTreeSet::new();
    for entry in &manifest.entries {
        if !artifacts.insert(entry.artifact.clone()) {
            return Err(CorpusValidationError::DuplicateArtifact(
                entry.artifact.clone(),
            ));
        }
        if entry.source.trim().is_empty() {
            return Err(CorpusValidationError::EmptyField("source"));
        }
        if entry.sha256.len() != 64
            || !entry
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(CorpusValidationError::InvalidDigest {
                artifact: entry.artifact.clone(),
                sha256: entry.sha256.clone(),
            });
        }
    }
    let mut canonical = manifest.clone();
    canonical.manifest_hash.clear();
    canonical
        .entries
        .sort_by(|left, right| left.artifact.cmp(&right.artifact));
    let bytes =
        serde_json::to_vec(&canonical).map_err(|_| CorpusValidationError::ManifestHashMismatch)?;
    if lowercase_hex(&Sha256::digest(bytes)) != manifest.manifest_hash {
        return Err(CorpusValidationError::ManifestHashMismatch);
    }
    Ok(())
}

/// Typed failures for the explicit self-hosting promotion gate.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum SelfHostingReviewError {
    /// A required review identity or rollback reference is empty.
    #[error("self-hosting review field `{0}` must not be empty")]
    EmptyField(&'static str),
    /// The differential report does not describe this review's compilers.
    #[error("self-hosting review compiler identities do not match its differential report")]
    CompilerMismatch,
    /// A frozen-corpus hash is not a lowercase SHA-256 digest.
    #[error("self-hosting review has an invalid corpus manifest hash")]
    InvalidManifestHash,
    /// Candidate output differences require review before promotion.
    #[error("self-hosting review contains differential output differences")]
    DifferentialNotEligible,
    /// A protected subsystem change lacks explicit human approval evidence.
    #[error("protected subsystem changes require human approval evidence")]
    ProtectedChangeNeedsApproval,
    /// Promotion cannot be authorized without explicit human evidence.
    #[error("promotion requires explicit human approval evidence")]
    PromotionNeedsApproval,
    /// Promotion evidence cannot be recorded before human approval.
    #[error("self-hosting review is not human-approved")]
    PromotionNotApproved,
    /// Promotion evidence must name a valid trusted-validator artifact.
    #[error("trusted-validator artifact hash is invalid")]
    InvalidValidatorArtifactHash,
    /// Promotion can only be applied to a prepared record.
    #[error("self-hosting promotion is not prepared")]
    PromotionNotPrepared,
    /// Rollback can only be applied to a promoted record.
    #[error("self-hosting promotion is not active")]
    PromotionNotActive,
    /// Protected subsystem names must be canonical and unique.
    #[error("protected subsystem list is not canonical")]
    NonCanonicalProtectedSubsystems,
}

/// Validates the self-hosting review gate without authorizing promotion.
pub fn validate_self_hosting_review(
    review: &SelfHostingReview,
) -> Result<(), SelfHostingReviewError> {
    if review.trusted_compiler.trim().is_empty() {
        return Err(SelfHostingReviewError::EmptyField("trusted_compiler"));
    }
    if review.candidate_compiler.trim().is_empty() {
        return Err(SelfHostingReviewError::EmptyField("candidate_compiler"));
    }
    if review.rollback_reference.trim().is_empty() {
        return Err(SelfHostingReviewError::EmptyField("rollback_reference"));
    }
    if review.corpus_manifest_hash.len() != 64
        || !review
            .corpus_manifest_hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(SelfHostingReviewError::InvalidManifestHash);
    }
    if review.differential.trusted_compiler != review.trusted_compiler
        || review.differential.candidate_compiler != review.candidate_compiler
    {
        return Err(SelfHostingReviewError::CompilerMismatch);
    }
    if !review.differential.eligible_for_review {
        return Err(SelfHostingReviewError::DifferentialNotEligible);
    }
    let mut canonical = review.protected_subsystems.clone();
    canonical.sort();
    canonical.dedup();
    if canonical != review.protected_subsystems
        || canonical.iter().any(|value| value.trim().is_empty())
    {
        return Err(SelfHostingReviewError::NonCanonicalProtectedSubsystems);
    }
    if !canonical.is_empty()
        && review
            .approval_evidence
            .as_deref()
            .is_none_or(|value| value.trim().is_empty())
    {
        return Err(SelfHostingReviewError::ProtectedChangeNeedsApproval);
    }
    if matches!(
        review.disposition,
        blueprint_domain::PromotionDisposition::HumanApproved
    ) && review
        .approval_evidence
        .as_deref()
        .is_none_or(|value| value.trim().is_empty())
    {
        return Err(SelfHostingReviewError::PromotionNeedsApproval);
    }
    Ok(())
}

/// Applies an explicit human approval to an otherwise valid self-hosting review.
/// Differential eligibility never performs this transition implicitly.
pub fn authorize_self_hosting_promotion(
    mut review: SelfHostingReview,
    approval_evidence: String,
) -> Result<SelfHostingReview, SelfHostingReviewError> {
    if approval_evidence.trim().is_empty() {
        return Err(SelfHostingReviewError::PromotionNeedsApproval);
    }
    validate_self_hosting_review(&review)?;
    review.approval_evidence = Some(approval_evidence);
    review.disposition = blueprint_domain::PromotionDisposition::HumanApproved;
    validate_self_hosting_review(&review)?;
    Ok(review)
}

/// Records an approved candidate release without mutating Git or promoting it implicitly.
pub fn record_self_hosting_promotion(
    review: SelfHostingReview,
    candidate_commit: String,
    release_tag: String,
    validator_artifact_hash: String,
) -> Result<SelfHostingPromotion, SelfHostingReviewError> {
    validate_self_hosting_review(&review)?;
    if !matches!(
        review.disposition,
        blueprint_domain::PromotionDisposition::HumanApproved
    ) {
        return Err(SelfHostingReviewError::PromotionNotApproved);
    }
    if candidate_commit.trim().is_empty() {
        return Err(SelfHostingReviewError::EmptyField("candidate_commit"));
    }
    if release_tag.trim().is_empty() {
        return Err(SelfHostingReviewError::EmptyField("release_tag"));
    }
    if validator_artifact_hash.len() != 64
        || !validator_artifact_hash
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    {
        return Err(SelfHostingReviewError::InvalidValidatorArtifactHash);
    }
    Ok(SelfHostingPromotion {
        review,
        candidate_commit,
        release_tag,
        validator_artifact_hash,
        status: blueprint_domain::PromotionStatus::Prepared,
    })
}

/// Applies the explicit release transition to a prepared promotion record.
/// This pure operation records state; the caller remains responsible for the
/// separately authorized Git/tag mutation and its execution evidence.
pub fn promote_self_hosting_promotion(
    mut promotion: SelfHostingPromotion,
) -> Result<SelfHostingPromotion, SelfHostingReviewError> {
    validate_self_hosting_review(&promotion.review)?;
    if !matches!(
        promotion.review.disposition,
        blueprint_domain::PromotionDisposition::HumanApproved
    ) {
        return Err(SelfHostingReviewError::PromotionNotApproved);
    }
    if !matches!(
        promotion.status,
        blueprint_domain::PromotionStatus::Prepared
    ) {
        return Err(SelfHostingReviewError::PromotionNotPrepared);
    }
    if promotion.candidate_commit.trim().is_empty() {
        return Err(SelfHostingReviewError::EmptyField("candidate_commit"));
    }
    if promotion.release_tag.trim().is_empty() {
        return Err(SelfHostingReviewError::EmptyField("release_tag"));
    }
    promotion.status = blueprint_domain::PromotionStatus::Promoted;
    Ok(promotion)
}

/// Records an explicit rollback transition using the review's trusted
/// rollback reference. No repository mutation is performed by this function.
pub fn rollback_self_hosting_promotion(
    mut promotion: SelfHostingPromotion,
) -> Result<SelfHostingPromotion, SelfHostingReviewError> {
    validate_self_hosting_review(&promotion.review)?;
    if !matches!(
        promotion.status,
        blueprint_domain::PromotionStatus::Promoted
    ) {
        return Err(SelfHostingReviewError::PromotionNotActive);
    }
    promotion.status = blueprint_domain::PromotionStatus::RolledBack;
    Ok(promotion)
}

#[derive(Serialize)]
struct GraphArtifactPayload<'a> {
    schema_version: u32,
    compiler_version: &'a str,
    nodes: &'a [blueprint_domain::GraphNode],
    edges: &'a [blueprint_domain::GraphEdge],
}

/// Canonical, provenance-bearing result of deterministic M1 graph compilation.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct GraphArtifact {
    /// Graph artifact schema version.
    pub schema_version: u32,
    /// Compiler version included in artifact identity.
    pub compiler_version: String,
    /// Canonically ordered typed nodes.
    pub nodes: Vec<blueprint_domain::GraphNode>,
    /// Canonically ordered explicit edges.
    pub edges: Vec<blueprint_domain::GraphEdge>,
    /// Lowercase SHA-256 of the graph payload excluding this field.
    pub artifact_hash: String,
}

/// Complete observable result of one transitive invalidation transition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvalidationResult {
    /// Graph state with exactly the affected cone marked stale.
    pub graph: GraphState,
    /// Canonically ordered nodes whose status is governed by this invalidation.
    pub stale_nodes: Vec<NodeRef>,
}

/// Validates, canonicalizes, and hashes one M1 graph state.
pub fn compile_graph(
    mut graph: GraphState,
    compiler_version: &str,
) -> Result<GraphArtifact, EngineError> {
    if compiler_version.trim().is_empty() {
        return Err(EngineError::EmptyCompilerVersion);
    }
    validate_graph(&graph)?;
    graph.nodes.sort();
    graph.edges.sort();
    let payload = GraphArtifactPayload {
        schema_version: 1,
        compiler_version,
        nodes: &graph.nodes,
        edges: &graph.edges,
    };
    let payload_bytes = serde_json::to_vec(&payload)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    let artifact_hash = lowercase_hex(&Sha256::digest(payload_bytes));
    Ok(GraphArtifact {
        schema_version: 1,
        compiler_version: compiler_version.to_owned(),
        nodes: graph.nodes,
        edges: graph.edges,
        artifact_hash,
    })
}

/// Serializes a graph artifact as compact canonical JSON with one trailing newline.
pub fn canonical_graph_artifact_bytes(artifact: &GraphArtifact) -> Result<Vec<u8>, EngineError> {
    let mut bytes = serde_json::to_vec(artifact)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Calculates every explicit transitive dependent of one exact changed node.
pub fn dependency_cone(graph: &GraphState, changed: &NodeRef) -> Result<Vec<NodeRef>, EngineError> {
    validate_graph(graph)?;
    let nodes = graph
        .nodes
        .iter()
        .map(blueprint_domain::GraphNode::reference)
        .collect::<BTreeSet<_>>();
    if !nodes.contains(changed) {
        return Err(EngineError::UnknownGraphNode(changed.clone()));
    }
    let mut adjacency = BTreeMap::<NodeRef, BTreeSet<NodeRef>>::new();
    for edge in &graph.edges {
        if let Some((upstream, dependent)) = edge.propagation_arc() {
            adjacency
                .entry(upstream.clone())
                .or_default()
                .insert(dependent.clone());
        }
    }

    let mut pending = adjacency.get(changed).cloned().unwrap_or_default();
    let mut affected = BTreeSet::new();
    while let Some(node) = pending.pop_first() {
        if affected.insert(node.clone())
            && let Some(dependents) = adjacency.get(&node)
        {
            pending.extend(dependents.iter().cloned());
        }
    }
    Ok(affected.into_iter().collect())
}

/// Returns only goal nodes in the exact transitive cone of a changed obligation.
///
/// This is the M3 invalidation boundary: unrelated goals are not returned, and
/// the changed obligation itself is not reported as a dependent goal.
pub fn dependent_goals_for_obligation(
    graph: &GraphState,
    changed_obligation: &NodeRef,
) -> Result<Vec<NodeRef>, EngineError> {
    let cone = dependency_cone(graph, changed_obligation)?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut goals = graph
        .nodes
        .iter()
        .filter(|node| node.kind == blueprint_domain::NodeKind::Goal)
        .map(blueprint_domain::GraphNode::reference)
        .filter(|node| cone.contains(node))
        .collect::<Vec<_>>();
    goals.sort();
    Ok(goals)
}

/// Returns architecture nodes in a compiled decision's exact dependency cone.
pub fn affected_architecture_nodes(
    graph: &GraphState,
    changed_decision: &NodeRef,
) -> Result<Vec<NodeRef>, EngineError> {
    let cone = dependency_cone(graph, changed_decision)?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut nodes = graph
        .nodes
        .iter()
        .filter(|node| {
            matches!(
                node.kind,
                blueprint_domain::NodeKind::ArchitectureComponent
                    | blueprint_domain::NodeKind::Interface
            )
        })
        .map(blueprint_domain::GraphNode::reference)
        .filter(|node| cone.contains(node))
        .collect::<Vec<_>>();
    nodes.sort();
    Ok(nodes)
}

/// Marks every and only node in the changed root's dependency cone stale.
pub fn invalidate_transitively(
    graph: &GraphState,
    changed: &NodeRef,
) -> Result<InvalidationResult, EngineError> {
    let stale_nodes = dependency_cone(graph, changed)?;
    let stale_set = stale_nodes.iter().cloned().collect::<BTreeSet<_>>();
    let mut invalidated = graph.clone();
    for node in &mut invalidated.nodes {
        if stale_set.contains(&node.reference()) {
            node.status = NodeStatus::Stale;
        }
    }
    Ok(InvalidationResult {
        graph: invalidated,
        stale_nodes,
    })
}

/// Returns every node outside a changed root and its dependency cone.
pub fn unaffected_by(graph: &GraphState, changed: &NodeRef) -> Result<Vec<NodeRef>, EngineError> {
    let affected = dependency_cone(graph, changed)?
        .into_iter()
        .collect::<BTreeSet<_>>();
    let mut unaffected = graph
        .nodes
        .iter()
        .map(blueprint_domain::GraphNode::reference)
        .filter(|node| node != changed && !affected.contains(node))
        .collect::<Vec<_>>();
    unaffected.sort();
    Ok(unaffected)
}

/// Returns nodes explicitly connected to a requirement by `TESTS` edges.
pub fn tests_for(graph: &GraphState, requirement: &NodeRef) -> Result<Vec<NodeRef>, EngineError> {
    validate_graph(graph)?;
    if !graph
        .nodes
        .iter()
        .any(|node| node.reference() == *requirement)
    {
        return Err(EngineError::UnknownGraphNode(requirement.clone()));
    }
    let mut tests = BTreeSet::new();
    for edge in &graph.edges {
        if edge.relationship != Relationship::Tests {
            continue;
        }
        if edge.to == *requirement {
            tests.insert(edge.from.clone());
        } else if edge.from == *requirement {
            tests.insert(edge.to.clone());
        }
    }
    Ok(tests.into_iter().collect())
}

/// Rejects any selected compilation target that is missing or stale.
pub fn validate_compilation_targets(
    graph: &GraphState,
    targets: &[NodeRef],
) -> Result<(), EngineError> {
    validate_graph(graph)?;
    let statuses = graph
        .nodes
        .iter()
        .map(|node| (node.reference(), node.status))
        .collect::<BTreeMap<_, _>>();
    for target in targets {
        let status = statuses
            .get(target)
            .ok_or_else(|| EngineError::UnknownGraphNode(target.clone()))?;
        if *status == NodeStatus::Stale {
            return Err(EngineError::StaleCompilationTarget(target.clone()));
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct GoalInteractionPayload<'a> {
    schema_version: u32,
    compiler_version: &'a str,
    goal_source: &'a GoalSource,
    goal_compilation: &'a GoalCompilation,
    candidate_resolutions: &'a [CandidateResolution],
    proof_obligations: &'a [DerivedGoalRecord],
    evidence_requirements: &'a [DerivedGoalRecord],
    failure_states: &'a [DerivedGoalRecord],
    counterexamples: &'a [DerivedGoalRecord],
    assumptions: &'a [String],
    affected_nodes: &'a [NodeRef],
    blocking_questions: &'a [BlockingQuestion],
}

/// Compiles a Codex proposal without allowing the proposal to bypass M0 validation.
pub fn compile_goal_proposal(
    mut project: ProjectSource,
    proposal: GoalProposal,
    compiler_version: &str,
) -> Result<GoalInteractionArtifact, EngineError> {
    if compiler_version.trim().is_empty() {
        return Err(EngineError::EmptyCompilerVersion);
    }
    validate_proposal_text(&proposal)?;
    let registry = project
        .terms
        .iter()
        .map(SemanticTerm::reference)
        .collect::<BTreeSet<_>>();
    let candidates = if proposal.candidates.is_empty() {
        vec![SemanticCandidate {
            phrase: proposal.outcome.clone(),
            blocking: true,
            term: None,
        }]
    } else {
        proposal.candidates.clone()
    };
    let mut seen_phrases = BTreeSet::new();
    let mut governing_terms = BTreeSet::new();
    let mut decision_phrases = Vec::with_capacity(candidates.len());
    let mut candidate_resolutions = Vec::with_capacity(candidates.len());
    for candidate in candidates {
        let phrase = candidate.phrase.trim().to_owned();
        if !seen_phrases.insert(phrase.clone()) {
            return Err(EngineError::DuplicateCandidatePhrase(phrase));
        }
        let (term, disposition, reason) = match candidate.term {
            Some(term) if registry.contains(&term) => {
                governing_terms.insert(term.clone());
                (Some(term), CandidateDisposition::Accepted, None)
            }
            Some(term) => (
                None,
                CandidateDisposition::RejectedCandidate,
                Some(format!(
                    "candidate term `{}@{}` is not registered; phrase remains unresolved",
                    term.id, term.version
                )),
            ),
            None => (
                None,
                CandidateDisposition::PreservedHole,
                Some("no exact registered term was proposed".to_owned()),
            ),
        };
        decision_phrases.push(blueprint_domain::DecisionPhrase {
            phrase: phrase.clone(),
            blocking: candidate.blocking,
            term,
        });
        candidate_resolutions.push(CandidateResolution {
            phrase,
            disposition,
            reason,
        });
    }
    decision_phrases.sort_by(|left, right| {
        (&left.phrase, &left.term, left.blocking).cmp(&(&right.phrase, &right.term, right.blocking))
    });
    candidate_resolutions.sort_by(|left, right| left.phrase.cmp(&right.phrase));
    let goal_source = GoalSource {
        id: proposal.id.clone(),
        version: proposal.version,
        status: blueprint_domain::GoalStatus::Draft,
        title: proposal.title.trim().to_owned(),
        outcome: proposal.outcome.trim().to_owned(),
        governing_terms: governing_terms.into_iter().collect(),
        decision_phrases,
    };
    project.goals.push(goal_source.clone());
    let compiled = compile_project(project, "0.1.0")?;
    let goal_compilation = compiled
        .goals
        .iter()
        .find(|goal| goal.goal_id == proposal.id && goal.goal_version == proposal.version)
        .cloned()
        .ok_or_else(|| EngineError::GoalNotFound {
            id: proposal.id.clone(),
            version: proposal.version,
        })?;

    let proof_obligations = derived_records(
        "proof-obligation",
        "Candidate proof obligation",
        &proposal.proof_obligations,
        &proposal.outcome,
        &proposal.id,
        "The desired outcome can be demonstrated by deterministic evidence.",
    )?;
    let evidence_requirements = derived_records(
        "evidence",
        "Candidate evidence requirement",
        &proposal.evidence_requirements,
        &proposal.outcome,
        &proposal.id,
        "An observable result and its evidence are recorded.",
    )?;
    let failure_states = derived_records(
        "failure",
        "Candidate failure state",
        &proposal.failure_states,
        &proposal.outcome,
        &proposal.id,
        "The desired outcome cannot be trusted while a blocking semantic hole remains.",
    )?;
    let counterexamples = derived_records(
        "counterexample",
        "Candidate counterexample",
        &proposal.counterexamples,
        &proposal.outcome,
        &proposal.id,
        "A result that bypasses its blocking semantic meaning is not accepted.",
    )?;
    let assumptions = normalize_text_list(&proposal.assumptions, "assumptions")?;
    let blocking_questions = blocking_questions(&goal_compilation, &registry)?;
    let mut affected_nodes = vec![NodeRef {
        id: NodeId::new(proposal.id.as_str())
            .map_err(|error| EngineError::Serialization(error.to_string()))?,
        version: proposal.version,
    }];
    for term in &goal_source.governing_terms {
        affected_nodes.push(NodeRef {
            id: NodeId::new(term.id.as_str())
                .map_err(|error| EngineError::Serialization(error.to_string()))?,
            version: term.version,
        });
    }
    affected_nodes.sort();
    affected_nodes.dedup();
    let mut artifact = GoalInteractionArtifact {
        schema_version: 1,
        compiler_version: compiler_version.to_owned(),
        goal_source,
        goal_compilation,
        candidate_resolutions,
        proof_obligations,
        evidence_requirements,
        failure_states,
        counterexamples,
        assumptions,
        affected_nodes,
        blocking_questions,
        artifact_hash: String::new(),
    };
    artifact.artifact_hash = goal_interaction_hash(&artifact)?;
    Ok(artifact)
}

/// Answers one unresolved goal phrase with an exact registered term reference.
pub fn answer_goal_question(
    mut project: ProjectSource,
    goal_id: GoalId,
    goal_version: TermVersion,
    phrase: &str,
    answer: TermRef,
    compiler_version: &str,
) -> Result<GoalInteractionArtifact, EngineError> {
    let registry = project
        .terms
        .iter()
        .map(SemanticTerm::reference)
        .collect::<BTreeSet<_>>();
    if !registry.contains(&answer) {
        return Err(EngineError::UnknownAnswerTerm {
            id: answer.id,
            version: answer.version,
        });
    }
    let Some(index) = project
        .goals
        .iter()
        .position(|goal| goal.id == goal_id && goal.version == goal_version)
    else {
        return Err(EngineError::GoalNotFound {
            id: goal_id,
            version: goal_version,
        });
    };
    let mut goal = project.goals[index].clone();
    let Some(candidate) = goal
        .decision_phrases
        .iter_mut()
        .find(|candidate| candidate.phrase == phrase.trim() && candidate.term.is_none())
    else {
        return Err(EngineError::QuestionNotFound {
            goal: goal_id,
            version: goal_version,
            phrase: phrase.to_owned(),
        });
    };
    candidate.term = Some(answer.clone());
    goal.governing_terms.push(answer);
    goal.governing_terms.sort();
    goal.governing_terms.dedup();
    goal.decision_phrases.sort_by(|left, right| {
        (&left.phrase, &left.term, left.blocking).cmp(&(&right.phrase, &right.term, right.blocking))
    });
    project.goals.remove(index);
    compile_goal_proposal(project, proposal_from_goal(&goal), compiler_version)
}

/// Serializes a goal interaction artifact as compact canonical JSON with one trailing newline.
pub fn canonical_goal_interaction_bytes(
    artifact: &GoalInteractionArtifact,
) -> Result<Vec<u8>, EngineError> {
    let payload = GoalInteractionPayload {
        schema_version: artifact.schema_version,
        compiler_version: &artifact.compiler_version,
        goal_source: &artifact.goal_source,
        goal_compilation: &artifact.goal_compilation,
        candidate_resolutions: &artifact.candidate_resolutions,
        proof_obligations: &artifact.proof_obligations,
        evidence_requirements: &artifact.evidence_requirements,
        failure_states: &artifact.failure_states,
        counterexamples: &artifact.counterexamples,
        assumptions: &artifact.assumptions,
        affected_nodes: &artifact.affected_nodes,
        blocking_questions: &artifact.blocking_questions,
    };
    let mut bytes = serde_json::to_vec(&payload)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Compiles an accepted M2 goal artifact into the first typed M3 proof contract.
///
/// Candidate records remain candidate records; this pass does not promote Codex
/// proposals to accepted facts. The source goal must have no blocking holes.
pub fn compile_outcome_proof_contract(
    artifact: &GoalInteractionArtifact,
) -> Result<OutcomeProofContract, EngineError> {
    if artifact.goal_compilation.readiness != GoalReadiness::ImplementationReady
        || !artifact.goal_compilation.semantic_holes.is_empty()
    {
        return Err(EngineError::UnresolvedOutcome {
            goal: artifact.goal_source.id.clone(),
        });
    }
    if artifact.compiler_version.trim().is_empty() {
        return Err(EngineError::EmptyCompilerVersion);
    }
    let mut records = Vec::new();
    let governing_terms = artifact.goal_source.governing_terms.clone();
    records.push(OutcomeProofRecord {
        node: NodeRef {
            id: NodeId::new(format!("{}.outcome", artifact.goal_source.id))
                .map_err(|error| EngineError::Serialization(error.to_string()))?,
            version: artifact.goal_source.version,
        },
        kind: OutcomeProofKind::Outcome,
        title: artifact.goal_source.title.clone(),
        statement: artifact.goal_source.outcome.clone(),
        governing_terms: governing_terms.clone(),
        provenance: DerivationProvenance::Deterministic,
        confidence: DerivationConfidence::Deterministic,
    });
    for (index, resolved) in artifact
        .goal_compilation
        .resolved_phrases
        .iter()
        .enumerate()
    {
        records.push(OutcomeProofRecord {
            node: NodeRef {
                id: NodeId::new(format!(
                    "{}.accepted-meaning.{}",
                    artifact.goal_source.id,
                    index + 1
                ))
                .map_err(|error| EngineError::Serialization(error.to_string()))?,
                version: artifact.goal_source.version,
            },
            kind: OutcomeProofKind::DerivationRecord,
            title: format!("Accepted meaning {}", index + 1),
            statement: format!(
                "Phrase `{}` is governed by registered term `{}@{}`.",
                resolved.phrase, resolved.term.id, resolved.term.version
            ),
            governing_terms: vec![resolved.term.clone()],
            provenance: DerivationProvenance::Accepted,
            confidence: DerivationConfidence::HumanAttested,
        });
    }
    append_candidate_records(
        &mut records,
        &artifact.proof_obligations,
        OutcomeProofKind::ProofObligation,
        &governing_terms,
    );
    append_candidate_records(
        &mut records,
        &artifact.evidence_requirements,
        OutcomeProofKind::EvidenceRequirement,
        &governing_terms,
    );
    append_candidate_records(
        &mut records,
        &artifact.failure_states,
        OutcomeProofKind::FailureState,
        &governing_terms,
    );
    append_candidate_records(
        &mut records,
        &artifact.counterexamples,
        OutcomeProofKind::Counterexample,
        &governing_terms,
    );
    derive_known_domain_records(
        &mut records,
        &artifact.goal_source.outcome,
        &governing_terms,
    )?;
    records.sort_by(|left, right| {
        (&left.kind, &left.node, &left.statement).cmp(&(&right.kind, &right.node, &right.statement))
    });
    let outcome_node = records
        .iter()
        .find(|record| record.kind == OutcomeProofKind::Outcome)
        .map(|record| record.node.clone())
        .ok_or_else(|| EngineError::Serialization("outcome record missing".to_owned()))?;
    let mut relationships = Vec::new();
    for record in &records {
        if record.node == outcome_node {
            continue;
        }
        let kind = match record.kind {
            OutcomeProofKind::EvidenceRequirement => OutcomeProofRelationshipKind::Supports,
            OutcomeProofKind::Counterexample => OutcomeProofRelationshipKind::Falsifies,
            OutcomeProofKind::DerivationRecord => OutcomeProofRelationshipKind::Derives,
            _ => OutcomeProofRelationshipKind::Requires,
        };
        relationships.push(OutcomeProofRelationship {
            from: outcome_node.clone(),
            to: record.node.clone(),
            kind,
            provenance: record.provenance,
        });
    }
    relationships.sort_by(|left, right| {
        (&left.from, &left.to, &left.kind, &left.provenance).cmp(&(
            &right.from,
            &right.to,
            &right.kind,
            &right.provenance,
        ))
    });
    let mut unresolved = artifact
        .goal_compilation
        .semantic_holes
        .iter()
        .map(|hole| hole.phrase.clone())
        .collect::<Vec<_>>();
    unresolved.extend(unsupported_claims(
        &artifact.goal_source.outcome,
        &artifact.proof_obligations,
        "proof obligation",
    ));
    unresolved.extend(unsupported_claims(
        &artifact.goal_source.outcome,
        &artifact.evidence_requirements,
        "evidence requirement",
    ));
    if !observable_or_testable(&artifact.goal_source.outcome) {
        unresolved.push(format!(
            "outcome is not observably or testably stated: {}",
            artifact.goal_source.outcome
        ));
    }
    unresolved.sort();
    unresolved.dedup();
    let mut contract = OutcomeProofContract {
        schema_version: 1,
        compiler_version: artifact.compiler_version.clone(),
        goal: NodeRef {
            id: NodeId::new(artifact.goal_source.id.as_str())
                .map_err(|error| EngineError::Serialization(error.to_string()))?,
            version: artifact.goal_source.version,
        },
        governing_terms,
        records,
        relationships,
        unresolved,
        artifact_hash: String::new(),
    };
    contract.artifact_hash = outcome_proof_hash(&contract)?;
    Ok(contract)
}

/// Serializes an M3 contract as canonical JSON with one trailing newline.
pub fn canonical_outcome_proof_bytes(
    contract: &OutcomeProofContract,
) -> Result<Vec<u8>, EngineError> {
    let mut payload = contract.clone();
    payload.artifact_hash.clear();
    let mut bytes = serde_json::to_vec(&payload)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn append_candidate_records(
    records: &mut Vec<OutcomeProofRecord>,
    source: &[DerivedGoalRecord],
    kind: OutcomeProofKind,
    governing_terms: &[TermRef],
) {
    records.extend(source.iter().map(|record| OutcomeProofRecord {
        node: record.node.clone(),
        kind,
        title: record.title.clone(),
        statement: record.statement.clone(),
        governing_terms: governing_terms.to_vec(),
        provenance: DerivationProvenance::CodexProposed,
        confidence: DerivationConfidence::Candidate,
    }));
}

fn unsupported_claims(outcome: &str, records: &[DerivedGoalRecord], label: &str) -> Vec<String> {
    let outcome_words = meaningful_words(outcome);
    records
        .iter()
        .filter(|record| meaningful_words(&record.statement).is_disjoint(&outcome_words))
        .map(|record| format!("unsupported {label}: {}", record.statement))
        .collect()
}

fn observable_or_testable(outcome: &str) -> bool {
    let lower = outcome.to_ascii_lowercase();
    [
        "can ",
        "exists",
        "record",
        "known",
        "observ",
        "test",
        "trust",
        "confirmed",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

fn meaningful_words(value: &str) -> BTreeSet<String> {
    const STOP_WORDS: &[&str] = &["a", "an", "and", "be", "can", "for", "is", "the", "to"];
    value
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| word.len() > 2 && !STOP_WORDS.contains(word))
        .map(str::to_ascii_lowercase)
        .collect()
}

fn derive_known_domain_records(
    records: &mut Vec<OutcomeProofRecord>,
    outcome: &str,
    governing_terms: &[TermRef],
) -> Result<(), EngineError> {
    if !outcome
        .to_ascii_lowercase()
        .contains("daily chair occupancy")
    {
        return Ok(());
    }
    let obligations = [
        (
            OutcomeProofKind::ProofObligation,
            "every occupied chair has an identified renter",
        ),
        (
            OutcomeProofKind::ProofObligation,
            "the chair and date are known",
        ),
        (OutcomeProofKind::ProofObligation, "payment state is known"),
        (OutcomeProofKind::ProofObligation, "attendance is confirmed"),
        (
            OutcomeProofKind::Invariant,
            "cancelled rentals are excluded",
        ),
        (
            OutcomeProofKind::RequiredBehaviour,
            "disputed evidence remains visible",
        ),
        (
            OutcomeProofKind::Invariant,
            "duplicate source events cannot duplicate occupancy",
        ),
    ];
    for (index, (kind, statement)) in obligations.into_iter().enumerate() {
        let id = NodeId::new(format!("blueprint.m3.chair-occupancy.{}", index + 1))
            .map_err(|error| EngineError::Serialization(error.to_string()))?;
        records.push(OutcomeProofRecord {
            node: NodeRef {
                id,
                version: TermVersion::new(1)
                    .map_err(|error| EngineError::Serialization(error.to_string()))?,
            },
            kind,
            title: format!("Chair occupancy obligation {}", index + 1),
            statement: statement.to_owned(),
            governing_terms: governing_terms.to_vec(),
            provenance: DerivationProvenance::Deterministic,
            confidence: DerivationConfidence::Deterministic,
        });
    }
    let id = NodeId::new("blueprint.m3.chair-occupancy.derivation")
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    records.push(OutcomeProofRecord {
        node: NodeRef {
            id,
            version: TermVersion::new(1)
                .map_err(|error| EngineError::Serialization(error.to_string()))?,
        },
        kind: OutcomeProofKind::DerivationRecord,
        title: "Chair occupancy derivation rule".to_owned(),
        statement: "The registered M3 chair-occupancy rule derives the seven required records from the outcome phrase.".to_owned(),
        governing_terms: governing_terms.to_vec(),
        provenance: DerivationProvenance::Deterministic,
        confidence: DerivationConfidence::Deterministic,
    });
    Ok(())
}

fn outcome_proof_hash(contract: &OutcomeProofContract) -> Result<String, EngineError> {
    let mut payload = contract.clone();
    payload.artifact_hash.clear();
    let bytes = serde_json::to_vec(&payload)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    Ok(lowercase_hex(&Sha256::digest(bytes)))
}

/// Validates the complete M4 decision kernel without selecting an alternative.
pub fn validate_decision_kernel(kernel: &DecisionKernel) -> Result<(), EngineError> {
    if kernel.question.trim().is_empty() {
        return Err(EngineError::InvalidDecisionKernel { field: "question" });
    }
    if kernel.scope.trim().is_empty() {
        return Err(EngineError::InvalidDecisionKernel { field: "scope" });
    }
    for (field, values) in [
        ("hard_constraints", &kernel.hard_constraints),
        ("soft_criteria", &kernel.soft_criteria),
        ("measurement_rules", &kernel.measurement_rules),
        ("minimum_thresholds", &kernel.minimum_thresholds),
        ("proof_obligations", &kernel.proof_obligations),
        ("validation_tests", &kernel.validation_tests),
    ] {
        if values.is_empty() || values.iter().any(|value| value.trim().is_empty()) {
            return Err(EngineError::InvalidDecisionKernel { field });
        }
    }
    if kernel.alternatives.is_empty() {
        return Err(EngineError::InvalidDecisionKernel {
            field: "alternatives",
        });
    }
    let mut ids = BTreeSet::new();
    for alternative in &kernel.alternatives {
        if alternative.id.trim().is_empty() || !ids.insert(alternative.id.clone()) {
            return Err(EngineError::InvalidDecisionKernel {
                field: "alternative.id",
            });
        }
        if alternative.statement.trim().is_empty() {
            return Err(EngineError::InvalidDecisionKernel {
                field: "alternative.statement",
            });
        }
    }
    match (&kernel.lifecycle, &kernel.selected_alternative) {
        (DecisionLifecycle::Compiled | DecisionLifecycle::Validated, Some(selected)) => {
            let alternative = kernel
                .alternatives
                .iter()
                .find(|alternative| alternative.id == *selected)
                .ok_or(EngineError::InvalidDecisionKernel {
                    field: "selected_alternative",
                })?;
            if !alternative.hard_constraint_violations.is_empty()
                || !alternative.kernel_tests_passed
                || kernel
                    .selection_rationale
                    .as_deref()
                    .is_none_or(str::is_empty)
            {
                return Err(EngineError::InvalidDecisionKernel {
                    field: "selection_rationale_or_validity",
                });
            }
        }
        (DecisionLifecycle::Compiled | DecisionLifecycle::Validated, None) => {
            return Err(EngineError::InvalidDecisionKernel {
                field: "selected_alternative",
            });
        }
        (_, _) => {}
    }
    Ok(())
}

/// Returns canonical, deterministically ordered decision-kernel bytes.
pub fn canonical_decision_kernel_bytes(kernel: &DecisionKernel) -> Result<Vec<u8>, EngineError> {
    validate_decision_kernel(kernel)?;
    let mut canonical = kernel.clone();
    canonical.governing_terms.sort();
    canonical.hard_constraints.sort();
    canonical.soft_criteria.sort();
    canonical.measurement_rules.sort();
    canonical.minimum_thresholds.sort();
    canonical.assumptions.sort();
    canonical.risks.sort();
    canonical.consequences.sort();
    canonical.proof_obligations.sort();
    canonical.validation_tests.sort();
    canonical
        .alternatives
        .sort_by(|left, right| left.id.cmp(&right.id));
    for alternative in &mut canonical.alternatives {
        alternative.hard_constraint_violations.sort();
        alternative.consequences.sort();
        alternative
            .evidence
            .sort_by(|left, right| left.id.cmp(&right.id));
    }
    let mut bytes = serde_json::to_vec(&canonical)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Compiles the M4 chair-rental evidence decision used by the milestone proof.
pub fn compile_chair_rental_decision() -> Result<DecisionKernel, EngineError> {
    let mut kernel = DecisionKernel {
        id: DecisionId::new("blueprint.decision.chair-rental-evidence")
            .map_err(|error| EngineError::Serialization(error.to_string()))?,
        lifecycle: DecisionLifecycle::Compiled,
        side_state: None,
        question: "What evidence confirms that a chair rental actually occurred?".to_owned(),
        scope: "remote studio chair occupancy and rental reconciliation".to_owned(),
        governing_terms: Vec::new(),
        hard_constraints: vec![
            "payment evidence is required".to_owned(),
            "attendance or accountable manager confirmation is required".to_owned(),
            "cancelled rentals cannot be counted as occupied".to_owned(),
        ],
        soft_criteria: vec![
            "remote verifiability".to_owned(),
            "dispute recoverability".to_owned(),
        ],
        measurement_rules: vec![
            "count a rental only when every hard constraint is satisfied".to_owned(),
            "preserve conflicting evidence as disputed".to_owned(),
        ],
        minimum_thresholds: vec!["all hard constraints pass".to_owned()],
        alternatives: vec![
            DecisionAlternative {
                id: "payment-only".to_owned(),
                statement: "payment received".to_owned(),
                hard_constraint_violations: vec![
                    "attendance or manager confirmation is missing".to_owned(),
                ],
                evidence: vec![DecisionEvidence {
                    id: "payment".to_owned(),
                    statement: "payment received".to_owned(),
                    provenance: DerivationProvenance::CodexProposed,
                }],
                consequences: vec!["overstates occupancy when payment is refunded or unused".to_owned()],
                kernel_tests_passed: false,
            },
            DecisionAlternative {
                id: "payment-and-check-in".to_owned(),
                statement: "payment received AND check-in recorded".to_owned(),
                hard_constraint_violations: Vec::new(),
                evidence: vec![DecisionEvidence {
                    id: "check-in".to_owned(),
                    statement: "check-in recorded".to_owned(),
                    provenance: DerivationProvenance::CodexProposed,
                }],
                consequences: vec!["supports occupancy and reconciliation".to_owned()],
                kernel_tests_passed: true,
            },
            DecisionAlternative {
                id: "payment-and-accountable-confirmation".to_owned(),
                statement: "payment received AND (check-in recorded OR manager confirmation recorded)".to_owned(),
                hard_constraint_violations: Vec::new(),
                evidence: vec![
                    DecisionEvidence {
                        id: "check-in".to_owned(),
                        statement: "check-in recorded".to_owned(),
                        provenance: DerivationProvenance::CodexProposed,
                    },
                    DecisionEvidence {
                        id: "manager-confirmation".to_owned(),
                        statement: "manager confirmation recorded".to_owned(),
                        provenance: DerivationProvenance::CodexProposed,
                    },
                ],
                consequences: vec![
                    "supports occupancy".to_owned(),
                    "supports payment reconciliation".to_owned(),
                    "preserves remote management visibility".to_owned(),
                    "exposes dispute and cancellation state".to_owned(),
                    "requires payment, check-in, and manager-confirmation sources".to_owned(),
                ],
                kernel_tests_passed: true,
            },
        ],
        evidence: vec![DecisionEvidence {
            id: "decision-kernel-test".to_owned(),
            statement: "Every alternative received the same hard-constraint and consequence tests.".to_owned(),
            provenance: DerivationProvenance::Deterministic,
        }],
        assumptions: vec!["The manager is authorized to confirm attendance.".to_owned()],
        risks: vec!["Conflicting check-in and manager evidence remains disputed.".to_owned()],
        consequences: vec![
            "occupancy state".to_owned(),
            "payment reconciliation".to_owned(),
            "remote management visibility".to_owned(),
            "dispute state".to_owned(),
            "cancellation handling".to_owned(),
            "data sources".to_owned(),
            "validation tests".to_owned(),
        ],
        reversibility: "The evidence rule can be superseded by a new version without rewriting this decision.".to_owned(),
        proof_obligations: vec![
            "Every accepted rental has payment and accountable attendance evidence.".to_owned(),
            "Cancelled rentals are excluded.".to_owned(),
        ],
        validation_tests: vec![
            "payment only is rejected".to_owned(),
            "payment plus check-in is accepted".to_owned(),
            "payment plus manager confirmation is accepted".to_owned(),
            "cancelled rental is excluded".to_owned(),
        ],
        selected_alternative: Some("payment-and-accountable-confirmation".to_owned()),
        selection_rationale: Some("It is the least restrictive alternative that satisfies every hard constraint and preserves accountable remote evidence.".to_owned()),
    };
    validate_decision_kernel(&kernel)?;
    kernel
        .alternatives
        .sort_by(|left, right| left.id.cmp(&right.id));
    Ok(kernel)
}

fn goal_interaction_hash(artifact: &GoalInteractionArtifact) -> Result<String, EngineError> {
    let payload = GoalInteractionPayload {
        schema_version: artifact.schema_version,
        compiler_version: &artifact.compiler_version,
        goal_source: &artifact.goal_source,
        goal_compilation: &artifact.goal_compilation,
        candidate_resolutions: &artifact.candidate_resolutions,
        proof_obligations: &artifact.proof_obligations,
        evidence_requirements: &artifact.evidence_requirements,
        failure_states: &artifact.failure_states,
        counterexamples: &artifact.counterexamples,
        assumptions: &artifact.assumptions,
        affected_nodes: &artifact.affected_nodes,
        blocking_questions: &artifact.blocking_questions,
    };
    let payload_bytes = serde_json::to_vec(&payload)
        .map_err(|error| EngineError::Serialization(error.to_string()))?;
    Ok(lowercase_hex(&Sha256::digest(payload_bytes)))
}

fn validate_proposal_text(proposal: &GoalProposal) -> Result<(), EngineError> {
    for (field, value) in [
        ("title", proposal.title.as_str()),
        ("outcome", proposal.outcome.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(EngineError::InvalidGoalProposalField { field });
        }
    }
    for candidate in &proposal.candidates {
        if candidate.phrase.trim().is_empty() {
            return Err(EngineError::InvalidGoalProposalField {
                field: "candidate.phrase",
            });
        }
    }
    Ok(())
}

fn normalize_text_list(values: &[String], field: &'static str) -> Result<Vec<String>, EngineError> {
    let mut normalized = Vec::with_capacity(values.len());
    for value in values {
        let value = value.trim().to_owned();
        if value.is_empty() {
            return Err(EngineError::InvalidGoalProposalField { field });
        }
        normalized.push(value);
    }
    normalized.sort();
    normalized.dedup();
    Ok(normalized)
}

fn derived_records(
    prefix: &str,
    title: &str,
    values: &[String],
    outcome: &str,
    goal_id: &GoalId,
    fallback: &str,
) -> Result<Vec<DerivedGoalRecord>, EngineError> {
    let normalized = if values.is_empty() {
        vec![format!("{fallback} Outcome: {}", outcome.trim())]
    } else {
        normalize_text_list(values, "derived record")?
    };
    normalized
        .into_iter()
        .enumerate()
        .map(|(index, statement)| {
            let id = NodeId::new(format!(
                "blueprint.{prefix}.{}.{}",
                goal_id.as_str(),
                index + 1
            ))
            .map_err(|error| EngineError::Serialization(error.to_string()))?;
            Ok(DerivedGoalRecord {
                node: NodeRef {
                    id,
                    version: TermVersion::new(1)
                        .map_err(|error| EngineError::Serialization(error.to_string()))?,
                },
                title: format!("{title} {}", index + 1),
                statement,
            })
        })
        .collect()
}

fn blocking_questions(
    goal: &GoalCompilation,
    registry: &BTreeSet<TermRef>,
) -> Result<Vec<BlockingQuestion>, EngineError> {
    let mut holes = goal
        .semantic_holes
        .iter()
        .filter(|hole| hole.blocking)
        .collect::<Vec<_>>();
    holes.sort_by(|left, right| left.phrase.cmp(&right.phrase));
    holes
        .into_iter()
        .enumerate()
        .map(|(index, hole)| {
            let id = QuestionId::new(format!(
                "blueprint.question.{}.{}",
                goal.goal_id.as_str(),
                index + 1
            ))
            .map_err(|error| EngineError::Serialization(error.to_string()))?;
            Ok(BlockingQuestion {
                id,
                goal_id: goal.goal_id.clone(),
                phrase: hole.phrase.clone(),
                question: format!(
                    "Which registered meaning should resolve `{}` for goal `{}`?",
                    hole.phrase, goal.goal_id
                ),
                candidate_terms: registry.iter().cloned().collect(),
            })
        })
        .collect()
}

fn proposal_from_goal(goal: &GoalSource) -> GoalProposal {
    GoalProposal {
        id: goal.id.clone(),
        version: goal.version,
        title: goal.title.clone(),
        outcome: goal.outcome.clone(),
        candidates: goal
            .decision_phrases
            .iter()
            .map(|phrase| SemanticCandidate {
                phrase: phrase.phrase.clone(),
                blocking: phrase.blocking,
                term: phrase.term.clone(),
            })
            .collect(),
        proof_obligations: Vec::new(),
        evidence_requirements: Vec::new(),
        failure_states: Vec::new(),
        counterexamples: Vec::new(),
        assumptions: Vec::new(),
    }
}

fn lowercase_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{
        ActionPacketInput, CompilationState, CompilerContext, CompilerPass, CompilerPipeline,
        EngineError, PassError, PassOutput, affected_architecture_nodes, answer_goal_question,
        apply_workbench_mutation, authorize_self_hosting_promotion, build_frozen_corpus_manifest,
        build_loop_state_hash, canonical_action_packet_bytes, canonical_artifact_bytes,
        canonical_continuation_record_bytes, canonical_controlled_goal_compilation_bytes,
        canonical_decision_kernel_bytes, canonical_goal_interaction_bytes,
        canonical_graph_artifact_bytes, canonical_intent_frame_bytes,
        canonical_outcome_proof_bytes, canonical_resolution_packet_bytes,
        canonical_workbench_projection_bytes, compare_frozen_corpus, compile_action_packet,
        compile_bounded_repair_objective, compile_chair_rental_decision,
        compile_controlled_goal_source, compile_goal_proposal, compile_graph,
        compile_outcome_proof_contract, compile_project, compile_trusted_validator_artifact,
        compile_workbench_projection, compile_workbench_projection_with_loop, dependency_cone,
        dependent_goals_for_obligation, evaluate_workbench_mutation, invalidate_intent_correction,
        invalidate_transitively, lowercase_hex, prepare_continuation,
        promote_self_hosting_promotion, qualify_evidence, record_self_hosting_promotion,
        resume_continuation, rollback_self_hosting_promotion, select_ready_objective, tests_for,
        unaffected_by, validate_build_objective, validate_compilation_targets,
        validate_decision_kernel, validate_frozen_corpus_manifest, validate_intent_frame,
        validate_intent_frame_set, validate_intent_objective_targets, validate_resolution_packet,
        validate_resolution_packet_dependency_cone, validate_self_hosting_review,
        validate_trusted_validator_artifact, verify_novel_claim,
    };
    use blueprint_domain::{
        ActionPacket, BoundedExperiment, BuildLoopState, BuildObjective, CandidateDisposition,
        ClaimAdmissionDisposition, ClaimEvidenceRequirement, ClaimEvidenceState,
        ContinuationStatus, ControlledGoalReadiness, ControlledGoalSource, ControlledSourceSegment,
        ControlledSourceSegmentKind, CorpusEntry, DecisionLifecycle, DecisionPhrase,
        DifferentialReport, EdgeId, EvidenceAuthority, EvidenceFreshness, EvidenceObservationState,
        EvidenceQualificationFailure, EvidenceReliability, ExecutionRecord, ExecutionStatus,
        ExperimentObservation, FailureClass, FrozenCorpusManifest, GoalId, GoalInteractionArtifact,
        GoalProposal, GoalReadiness, GoalSource, GoalStatus, GraphEdge, GraphNode, GraphState,
        IntentEpistemicStatus, IntentExpectedOutput, IntentFrame, IntentFrameId, IntentLineage,
        IntentProofRequirement, IntentScopeChange, IntentSourceReference, IntentSpeechAct,
        InvalidationDirection, LoopDecision, LoopStopReason, NodeId, NodeKind, NodeRef, NodeStatus,
        NovelClaimDisposition, NovelClaimLifecycle, ObjectiveStatus, ObservationRequirement,
        PassId, ProjectSource, PromotionDisposition, QualifiedEvidenceRecord, QuestionId,
        Relationship, ResolutionAuthority, ResolutionBudget, ResolutionBudgetDimension,
        ResolutionDisposition, ResolutionHumanAction, ResolutionPacket, ResolutionQuestionClass,
        Reversibility, SelfHostingReview, SemanticCandidate, SemanticClosureClaim,
        SemanticInventoryStatus, SemanticTerm, SourceHash, SourceRef, TermId, TermRef, TermStatus,
        TermVersion, ValidationResult, WorkbenchMutation, WorkbenchMutationProposal,
        WorkbenchOperationDisposition,
    };
    use sha2::{Digest, Sha256};
    use std::collections::BTreeSet;

    fn source(unresolved: bool) -> Result<ProjectSource, Box<dyn std::error::Error>> {
        let term_ref = TermRef {
            id: TermId::new("language.semantic-term")?,
            version: TermVersion::new(1)?,
        };
        Ok(ProjectSource {
            terms: vec![SemanticTerm {
                id: term_ref.id.clone(),
                version: term_ref.version,
                status: TermStatus::Locked,
                scope: vec!["blueprint-compiler".to_owned()],
                title: "Semantic term".to_owned(),
                definition: "Reusable meaning.".to_owned(),
                exclusions: vec!["Unresolved phrase.".to_owned()],
                implications: vec!["Meaning remains stable.".to_owned()],
                examples: Vec::new(),
                counterexamples: Vec::new(),
            }],
            goals: vec![GoalSource {
                id: GoalId::new("blueprint.goal.demo")?,
                version: TermVersion::new(1)?,
                status: GoalStatus::Draft,
                title: "Demo".to_owned(),
                outcome: "A deterministic result exists.".to_owned(),
                governing_terms: vec![term_ref.clone()],
                decision_phrases: vec![DecisionPhrase {
                    phrase: "trusted result".to_owned(),
                    blocking: true,
                    term: (!unresolved).then_some(term_ref),
                }],
            }],
        })
    }

    fn accepted_goal_artifact() -> Result<GoalInteractionArtifact, Box<dyn std::error::Error>> {
        let term = TermRef {
            id: TermId::new("language.semantic-term")?,
            version: TermVersion::new(1)?,
        };
        Ok(compile_goal_proposal(
            source(false)?,
            GoalProposal {
                id: GoalId::new("blueprint.goal.m3-contract")?,
                version: TermVersion::new(1)?,
                title: "M3 contract".to_owned(),
                outcome: "A deterministic proof account exists.".to_owned(),
                candidates: vec![SemanticCandidate {
                    phrase: "trusted result".to_owned(),
                    blocking: true,
                    term: Some(term),
                }],
                proof_obligations: vec!["The account is reproducible.".to_owned()],
                evidence_requirements: vec!["Canonical bytes exist.".to_owned()],
                failure_states: vec!["A stale account is accepted.".to_owned()],
                counterexamples: vec!["The same event is counted twice.".to_owned()],
                assumptions: Vec::new(),
            },
            "0.4.0",
        )?)
    }

    #[test]
    fn m3_contract_preserves_candidate_provenance_and_bytes()
    -> Result<(), Box<dyn std::error::Error>> {
        let first = compile_outcome_proof_contract(&accepted_goal_artifact()?)?;
        let second = compile_outcome_proof_contract(&accepted_goal_artifact()?)?;
        assert_eq!(first.artifact_hash, second.artifact_hash);
        assert_eq!(
            canonical_outcome_proof_bytes(&first)?,
            canonical_outcome_proof_bytes(&second)?
        );
        assert!(first.records.iter().any(|record| {
            record.kind == blueprint_domain::OutcomeProofKind::ProofObligation
                && record.provenance == blueprint_domain::DerivationProvenance::CodexProposed
        }));
        assert!(first.records.iter().any(|record| {
            record.kind == blueprint_domain::OutcomeProofKind::Outcome
                && record.provenance == blueprint_domain::DerivationProvenance::Deterministic
        }));
        assert!(first.records.iter().any(|record| {
            record.kind == blueprint_domain::OutcomeProofKind::DerivationRecord
                && record.provenance == blueprint_domain::DerivationProvenance::Accepted
        }));
        Ok(())
    }

    #[test]
    fn m3_contract_rejects_unresolved_goal() -> Result<(), Box<dyn std::error::Error>> {
        let artifact = compile_goal_proposal(
            source(true)?,
            GoalProposal {
                id: GoalId::new("blueprint.goal.m3-blocked")?,
                version: TermVersion::new(1)?,
                title: "Blocked".to_owned(),
                outcome: "A result exists.".to_owned(),
                candidates: vec![SemanticCandidate {
                    phrase: "unknown meaning".to_owned(),
                    blocking: true,
                    term: None,
                }],
                proof_obligations: Vec::new(),
                evidence_requirements: Vec::new(),
                failure_states: Vec::new(),
                counterexamples: Vec::new(),
                assumptions: Vec::new(),
            },
            "0.4.0",
        )?;
        assert!(matches!(
            compile_outcome_proof_contract(&artifact),
            Err(EngineError::UnresolvedOutcome { .. })
        ));
        Ok(())
    }

    #[test]
    fn m3_chair_occupancy_derivation_persists_required_records()
    -> Result<(), Box<dyn std::error::Error>> {
        let term = TermRef {
            id: TermId::new("language.semantic-term")?,
            version: TermVersion::new(1)?,
        };
        let artifact = compile_goal_proposal(
            source(false)?,
            GoalProposal {
                id: GoalId::new("blueprint.goal.chair-occupancy")?,
                version: TermVersion::new(1)?,
                title: "Chair occupancy".to_owned(),
                outcome: "A remote studio owner can trust daily chair occupancy.".to_owned(),
                candidates: vec![SemanticCandidate {
                    phrase: "daily chair occupancy".to_owned(),
                    blocking: true,
                    term: Some(term),
                }],
                proof_obligations: Vec::new(),
                evidence_requirements: Vec::new(),
                failure_states: Vec::new(),
                counterexamples: Vec::new(),
                assumptions: Vec::new(),
            },
            "0.4.0",
        )?;
        let contract = compile_outcome_proof_contract(&artifact)?;
        let statements = contract
            .records
            .iter()
            .map(|record| record.statement.as_str())
            .collect::<BTreeSet<_>>();
        assert!(statements.contains("every occupied chair has an identified renter"));
        assert!(statements.contains("duplicate source events cannot duplicate occupancy"));
        assert_eq!(
            contract
                .records
                .iter()
                .filter(|record| record.provenance
                    == blueprint_domain::DerivationProvenance::Deterministic)
                .count(),
            9
        );
        assert_eq!(contract.relationships.len(), contract.records.len() - 1);
        Ok(())
    }

    #[test]
    fn m4_chair_rental_kernel_rejects_invalid_alternative_and_compiles_rule()
    -> Result<(), Box<dyn std::error::Error>> {
        let kernel = compile_chair_rental_decision()?;
        assert_eq!(kernel.lifecycle, DecisionLifecycle::Compiled);
        assert_eq!(
            kernel.selected_alternative.as_deref(),
            Some("payment-and-accountable-confirmation")
        );
        let payment_only = kernel
            .alternatives
            .iter()
            .find(|alternative| alternative.id == "payment-only")
            .ok_or("payment-only alternative missing")?;
        assert!(!payment_only.hard_constraint_violations.is_empty());
        assert_eq!(
            kernel
                .alternatives
                .iter()
                .find(|alternative| alternative.id == "payment-and-accountable-confirmation")
                .ok_or("selected alternative missing")?
                .statement,
            "payment received AND (check-in recorded OR manager confirmation recorded)"
        );
        assert_eq!(
            canonical_decision_kernel_bytes(&kernel)?,
            canonical_decision_kernel_bytes(&kernel)?
        );
        Ok(())
    }

    #[test]
    fn m4_compiled_kernel_requires_valid_selection() -> Result<(), Box<dyn std::error::Error>> {
        let mut kernel = compile_chair_rental_decision()?;
        kernel.selected_alternative = Some("payment-only".to_owned());
        assert!(validate_decision_kernel(&kernel).is_err());
        Ok(())
    }

    #[test]
    fn unresolved_phrase_creates_a_blocking_hole() -> Result<(), Box<dyn std::error::Error>> {
        let artifact = compile_project(source(true)?, "0.1.0")?;
        let goal = artifact.goals.first().ok_or("missing compiled goal")?;
        assert_eq!(goal.semantic_holes.len(), 1);
        assert_eq!(goal.semantic_closure.detected_holes, 1);
        assert_eq!(
            goal.semantic_closure.inventory_status,
            SemanticInventoryStatus::Incomplete
        );
        assert_eq!(
            goal.semantic_closure.closure_claim,
            SemanticClosureClaim::Provisional
        );
        assert_eq!(goal.readiness, GoalReadiness::BlockedByMeaning);
        Ok(())
    }

    #[test]
    fn zero_detected_holes_does_not_claim_complete_semantic_closure()
    -> Result<(), Box<dyn std::error::Error>> {
        let artifact = compile_project(source(false)?, "0.1.0")?;
        let goal = artifact.goals.first().ok_or("missing compiled goal")?;
        assert_eq!(goal.semantic_closure.detected_holes, 0);
        assert_eq!(
            goal.semantic_closure.inventory_status,
            SemanticInventoryStatus::Incomplete
        );
        assert_eq!(
            goal.semantic_closure.closure_claim,
            SemanticClosureClaim::Provisional
        );
        assert_eq!(goal.readiness, GoalReadiness::ImplementationReady);
        Ok(())
    }

    #[test]
    fn identical_source_produces_identical_artifact_hash_and_bytes()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = source(false)?;
        let first = compile_project(source.clone(), "0.1.0")?;
        let second = compile_project(source, "0.1.0")?;
        assert_eq!(first.artifact_hash, second.artifact_hash);
        assert_eq!(
            canonical_artifact_bytes(&first)?,
            canonical_artifact_bytes(&second)?
        );
        Ok(())
    }

    #[test]
    fn compiler_version_participates_in_artifact_identity() -> Result<(), Box<dyn std::error::Error>>
    {
        let source = source(false)?;
        let first = compile_project(source.clone(), "0.1.0")?;
        let second = compile_project(source, "0.1.1")?;
        assert_ne!(first.artifact_hash, second.artifact_hash);
        Ok(())
    }

    #[test]
    fn source_enumeration_order_does_not_change_artifact_identity()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut ordered = source(false)?;
        let mut second_term = ordered.terms[0].clone();
        second_term.id = TermId::new("language.second-term")?;
        ordered.terms.push(second_term);
        ordered.terms[0].scope.push("codex-execution".to_owned());
        let mut reversed = ordered.clone();
        reversed.terms.reverse();
        reversed.terms[1].scope.reverse();

        let first = compile_project(ordered, "0.1.0")?;
        let second = compile_project(reversed, "0.1.0")?;
        assert_eq!(first.artifact_hash, second.artifact_hash);
        Ok(())
    }

    #[test]
    fn non_blocking_hole_is_preserved_without_blocking_readiness()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut source = source(true)?;
        source.goals[0].decision_phrases[0].blocking = false;
        let artifact = compile_project(source, "0.1.0")?;
        let goal = artifact.goals.first().ok_or("missing compiled goal")?;
        assert_eq!(goal.semantic_holes.len(), 1);
        assert_eq!(goal.semantic_closure.detected_holes, 1);
        assert_eq!(
            goal.semantic_closure.inventory_status,
            SemanticInventoryStatus::Incomplete
        );
        assert_eq!(
            goal.semantic_closure.closure_claim,
            SemanticClosureClaim::Provisional
        );
        assert_eq!(goal.readiness, GoalReadiness::ImplementationReady);
        Ok(())
    }

    struct IdentityPass {
        id: PassId,
    }

    impl CompilerPass for IdentityPass {
        fn id(&self) -> &PassId {
            &self.id
        }

        fn execute(
            &self,
            input: &CompilationState,
            _context: &CompilerContext,
        ) -> Result<PassOutput, PassError> {
            Ok(PassOutput {
                state: input.clone(),
            })
        }
    }

    #[test]
    fn passes_run_in_declared_order() -> Result<(), Box<dyn std::error::Error>> {
        let first = PassId::new("first-pass")?;
        let second = PassId::new("second-pass")?;
        let pipeline = CompilerPipeline::new(vec![
            Box::new(IdentityPass { id: first.clone() }),
            Box::new(IdentityPass { id: second.clone() }),
        ])?;
        let state = pipeline.execute(
            CompilationState::new(ProjectSource::default()),
            &CompilerContext {
                compiler_version: "0.1.0".to_owned(),
            },
        )?;
        assert_eq!(state.completed_passes, vec![first, second]);
        Ok(())
    }

    #[test]
    fn duplicate_pass_ids_fail() -> Result<(), Box<dyn std::error::Error>> {
        let id = PassId::new("same-pass")?;
        let result = CompilerPipeline::new(vec![
            Box::new(IdentityPass { id: id.clone() }),
            Box::new(IdentityPass { id }),
        ]);
        assert!(matches!(result, Err(EngineError::DuplicatePassId(_))));
        Ok(())
    }

    #[test]
    fn goal_proposal_accepts_rejects_and_preserves_candidate_meanings()
    -> Result<(), Box<dyn std::error::Error>> {
        let known = TermRef {
            id: TermId::new("language.semantic-term")?,
            version: TermVersion::new(1)?,
        };
        let proposal = GoalProposal {
            id: GoalId::new("blueprint.goal.interactive")?,
            version: TermVersion::new(1)?,
            title: "Interactive goal".to_owned(),
            outcome: "A deterministic interactive result exists.".to_owned(),
            candidates: vec![
                SemanticCandidate {
                    phrase: "known meaning".to_owned(),
                    blocking: true,
                    term: Some(known.clone()),
                },
                SemanticCandidate {
                    phrase: "future meaning".to_owned(),
                    blocking: true,
                    term: Some(TermRef {
                        id: TermId::new("language.future-meaning")?,
                        version: TermVersion::new(1)?,
                    }),
                },
                SemanticCandidate {
                    phrase: "open meaning".to_owned(),
                    blocking: true,
                    term: None,
                },
            ],
            proof_obligations: vec!["A deterministic proof exists.".to_owned()],
            evidence_requirements: Vec::new(),
            failure_states: Vec::new(),
            counterexamples: Vec::new(),
            assumptions: vec!["The source is available.".to_owned()],
        };
        let artifact = compile_goal_proposal(source(false)?, proposal, "0.3.0")?;
        assert_eq!(
            artifact.goal_compilation.readiness,
            GoalReadiness::BlockedByMeaning
        );
        assert_eq!(artifact.blocking_questions.len(), 2);
        assert!(
            artifact
                .candidate_resolutions
                .iter()
                .any(|candidate| candidate.disposition == CandidateDisposition::Accepted)
        );
        assert!(
            artifact
                .candidate_resolutions
                .iter()
                .any(|candidate| candidate.disposition == CandidateDisposition::RejectedCandidate)
        );
        assert!(
            artifact
                .candidate_resolutions
                .iter()
                .any(|candidate| candidate.disposition == CandidateDisposition::PreservedHole)
        );
        assert_eq!(
            canonical_goal_interaction_bytes(&artifact)?,
            canonical_goal_interaction_bytes(&artifact)?
        );
        Ok(())
    }

    #[test]
    fn answering_one_goal_question_recompiles_without_model_or_path_authority()
    -> Result<(), Box<dyn std::error::Error>> {
        let proposal = GoalProposal {
            id: GoalId::new("blueprint.goal.answer")?,
            version: TermVersion::new(1)?,
            title: "Answerable goal".to_owned(),
            outcome: "A deterministic answer exists.".to_owned(),
            candidates: vec![SemanticCandidate {
                phrase: "open meaning".to_owned(),
                blocking: true,
                term: None,
            }],
            proof_obligations: Vec::new(),
            evidence_requirements: Vec::new(),
            failure_states: Vec::new(),
            counterexamples: Vec::new(),
            assumptions: Vec::new(),
        };
        let mut project = source(false)?;
        let initial = compile_goal_proposal(project.clone(), proposal, "0.3.0")?;
        project.goals.push(initial.goal_source.clone());
        assert!(matches!(
            answer_goal_question(
                project.clone(),
                GoalId::new("blueprint.goal.answer")?,
                TermVersion::new(1)?,
                "open meaning",
                TermRef {
                    id: TermId::new("language.missing")?,
                    version: TermVersion::new(1)?,
                },
                "0.3.0"
            ),
            Err(EngineError::UnknownAnswerTerm { .. })
        ));
        let answered = answer_goal_question(
            project,
            GoalId::new("blueprint.goal.answer")?,
            TermVersion::new(1)?,
            "open meaning",
            TermRef {
                id: TermId::new("language.semantic-term")?,
                version: TermVersion::new(1)?,
            },
            "0.3.0",
        )?;
        assert_eq!(
            answered.goal_compilation.readiness,
            GoalReadiness::ImplementationReady
        );
        assert!(answered.blocking_questions.is_empty());
        assert_ne!(initial.artifact_hash, answered.artifact_hash);
        Ok(())
    }

    fn graph_node(id: &str, kind: NodeKind) -> Result<GraphNode, Box<dyn std::error::Error>> {
        Ok(GraphNode {
            id: NodeId::new(id)?,
            version: TermVersion::new(1)?,
            kind,
            status: NodeStatus::Current,
            source: SourceRef::new(format!(".blueprint/graph/{id}.md"))?,
            source_hash: SourceHash::new("a".repeat(64))?,
            title: id.to_owned(),
            statement: "Bounded graph meaning.".to_owned(),
        })
    }

    fn graph_edge(
        id: &str,
        relationship: Relationship,
        from: &GraphNode,
        to: &GraphNode,
        invalidation: InvalidationDirection,
    ) -> Result<GraphEdge, Box<dyn std::error::Error>> {
        Ok(GraphEdge {
            id: EdgeId::new(id)?,
            relationship,
            from: from.reference(),
            to: to.reference(),
            invalidation,
            source: SourceRef::new(format!(".blueprint/graph/edges/{id}.md"))?,
            rationale: "Explicit graph connection.".to_owned(),
        })
    }

    fn graph() -> Result<GraphState, Box<dyn std::error::Error>> {
        let term = graph_node("blueprint.term.upstream", NodeKind::SemanticTerm)?;
        let goal = graph_node("blueprint.goal.affected", NodeKind::Goal)?;
        let decision = graph_node("blueprint.decision.affected", NodeKind::Decision)?;
        let requirement = graph_node("blueprint.requirement.unaffected", NodeKind::Requirement)?;
        let evaluation = graph_node("blueprint.evaluation.unaffected", NodeKind::Evaluation)?;
        Ok(GraphState {
            nodes: vec![
                term.clone(),
                goal.clone(),
                decision.clone(),
                requirement.clone(),
                evaluation.clone(),
            ],
            edges: vec![
                graph_edge(
                    "blueprint.edge.term-goal",
                    Relationship::Governs,
                    &term,
                    &goal,
                    InvalidationDirection::FromTo,
                )?,
                graph_edge(
                    "blueprint.edge.goal-decision",
                    Relationship::Constrains,
                    &goal,
                    &decision,
                    InvalidationDirection::FromTo,
                )?,
                graph_edge(
                    "blueprint.edge.evaluation-requirement",
                    Relationship::Tests,
                    &evaluation,
                    &requirement,
                    InvalidationDirection::None,
                )?,
            ],
        })
    }

    #[test]
    fn graph_serialization_is_byte_identical_and_order_independent()
    -> Result<(), Box<dyn std::error::Error>> {
        let ordered = graph()?;
        let mut reversed = ordered.clone();
        reversed.nodes.reverse();
        reversed.edges.reverse();
        let first = compile_graph(ordered, "0.2.0")?;
        let second = compile_graph(reversed, "0.2.0")?;
        assert_eq!(first.artifact_hash, second.artifact_hash);
        assert_eq!(
            canonical_graph_artifact_bytes(&first)?,
            canonical_graph_artifact_bytes(&second)?
        );
        Ok(())
    }

    #[test]
    fn dependency_cone_and_unaffected_query_are_exact() -> Result<(), Box<dyn std::error::Error>> {
        let graph = graph()?;
        let changed = graph.nodes[0].reference();
        let cone = dependency_cone(&graph, &changed)?;
        assert_eq!(
            cone,
            vec![
                graph
                    .nodes
                    .iter()
                    .find(|node| node.kind == NodeKind::Decision)
                    .ok_or("missing decision")?
                    .reference(),
                graph
                    .nodes
                    .iter()
                    .find(|node| node.kind == NodeKind::Goal)
                    .ok_or("missing goal")?
                    .reference(),
            ]
        );
        let unaffected = unaffected_by(&graph, &changed)?;
        assert_eq!(unaffected.len(), 2);
        assert!(unaffected.iter().all(|reference| !cone.contains(reference)));
        Ok(())
    }

    #[test]
    fn dependent_goal_query_returns_only_affected_goals() -> Result<(), Box<dyn std::error::Error>>
    {
        let graph = graph()?;
        let changed = graph.nodes[0].reference();
        let goals = dependent_goals_for_obligation(&graph, &changed)?;
        assert_eq!(goals.len(), 1);
        assert_eq!(goals[0].id.as_str(), "blueprint.goal.affected");
        Ok(())
    }

    #[test]
    fn affected_architecture_query_is_exact() -> Result<(), Box<dyn std::error::Error>> {
        let mut graph = graph()?;
        let decision = graph
            .nodes
            .iter()
            .find(|node| node.kind == NodeKind::Decision)
            .ok_or("missing decision")?
            .clone();
        let component = graph_node(
            "blueprint.component.affected",
            NodeKind::ArchitectureComponent,
        )?;
        graph.edges.push(graph_edge(
            "blueprint.edge.decision-component",
            Relationship::Constrains,
            &decision,
            &component,
            InvalidationDirection::FromTo,
        )?);
        graph.nodes.push(component.clone());
        let affected = affected_architecture_nodes(&graph, &decision.reference())?;
        assert_eq!(affected, vec![component.reference()]);
        Ok(())
    }

    #[test]
    fn transitive_invalidation_marks_only_cone_and_blocks_stale_target()
    -> Result<(), Box<dyn std::error::Error>> {
        let graph = graph()?;
        let changed = graph.nodes[0].reference();
        let result = invalidate_transitively(&graph, &changed)?;
        let actual_stale = result
            .graph
            .nodes
            .iter()
            .filter(|node| node.status == NodeStatus::Stale)
            .map(GraphNode::reference)
            .collect::<BTreeSet<_>>();
        assert_eq!(
            actual_stale,
            result.stale_nodes.iter().cloned().collect::<BTreeSet<_>>()
        );
        let stale_target = result.stale_nodes.first().ok_or("missing stale target")?;
        assert!(matches!(
            validate_compilation_targets(&result.graph, std::slice::from_ref(stale_target)),
            Err(EngineError::StaleCompilationTarget(_))
        ));
        let current_target = result
            .graph
            .nodes
            .iter()
            .find(|node| node.kind == NodeKind::Requirement)
            .ok_or("missing current target")?
            .reference();
        assert!(validate_compilation_targets(&result.graph, &[current_target]).is_ok());
        Ok(())
    }

    #[test]
    fn tests_for_returns_explicit_test_relationship() -> Result<(), Box<dyn std::error::Error>> {
        let graph = graph()?;
        let requirement = graph
            .nodes
            .iter()
            .find(|node| node.kind == NodeKind::Requirement)
            .ok_or("missing requirement")?
            .reference();
        let evaluation = graph
            .nodes
            .iter()
            .find(|node| node.kind == NodeKind::Evaluation)
            .ok_or("missing evaluation")?
            .reference();
        assert_eq!(tests_for(&graph, &requirement)?, vec![evaluation]);
        Ok(())
    }

    #[test]
    fn source_change_changes_graph_artifact_and_restoration_reproduces_it()
    -> Result<(), Box<dyn std::error::Error>> {
        let original_graph = graph()?;
        let original = compile_graph(original_graph.clone(), "0.2.0")?;
        let mut changed_graph = original_graph.clone();
        changed_graph.nodes[0].source_hash = SourceHash::new("b".repeat(64))?;
        let changed = compile_graph(changed_graph, "0.2.0")?;
        let restored = compile_graph(original_graph, "0.2.0")?;
        assert_ne!(original.artifact_hash, changed.artifact_hash);
        assert_eq!(original.artifact_hash, restored.artifact_hash);
        assert_eq!(
            canonical_graph_artifact_bytes(&original)?,
            canonical_graph_artifact_bytes(&restored)?
        );
        Ok(())
    }

    #[test]
    fn m6_action_packet_is_bounded_and_canonical() -> Result<(), Box<dyn std::error::Error>> {
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(blueprint_domain::NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let objective = BuildObjective {
            objective: node("blueprint.objective.demo")?,
            source_outcome: node("blueprint.outcome.demo")?,
            proof_obligations: vec![node("blueprint.obligation.demo")?],
            decisions: Vec::new(),
            architecture_change: Vec::new(),
            dependency_closure: vec![node("blueprint.obligation.demo")?],
            expected_repository_delta: vec!["crates/demo/src/lib.rs".to_owned()],
            completion_evidence: vec!["cargo test -p demo".to_owned()],
            reversibility: Reversibility::Reversible,
            priority: "central".to_owned(),
            risk: "bounded".to_owned(),
            status: ObjectiveStatus::Ready,
        };
        validate_build_objective(&objective)?;
        let packet = ActionPacket {
            packet: node("blueprint.packet.demo")?,
            objective: objective.objective.clone(),
            governing_terms: Vec::new(),
            requirements: vec![node("blueprint.obligation.demo")?],
            decisions: Vec::new(),
            affected_architecture: Vec::new(),
            allowed_paths: vec!["crates/demo/src/lib.rs".to_owned()],
            forbidden_paths: vec!["migrations".to_owned()],
            required_interfaces: vec!["Demo::run".to_owned()],
            invariants: vec!["No stale dependency is accepted".to_owned()],
            non_goals: vec!["No execution".to_owned()],
            required_commands: vec!["cargo test -p demo".to_owned()],
            acceptance_tests: vec!["occupancy proof passes".to_owned()],
            known_holes: Vec::new(),
            execution_budget: "one bounded action".to_owned(),
            reversibility: Reversibility::Reversible,
            source_artifact_hash: "a".repeat(64),
        };
        let first = canonical_action_packet_bytes(&packet)?;
        let second = canonical_action_packet_bytes(&packet)?;
        assert_eq!(first, second);
        let compiled = compile_action_packet(
            &objective,
            ActionPacketInput {
                governing_terms: vec![TermRef {
                    id: TermId::new("blueprint.action-packet")?,
                    version: TermVersion::new(1)?,
                }],
                packet: node("blueprint.packet.compiled")?,
                allowed_paths: vec!["crates/demo/src/lib.rs".to_owned()],
                forbidden_paths: vec!["migrations".to_owned()],
                required_interfaces: vec!["Demo::run".to_owned()],
                invariants: vec!["No stale dependency is accepted".to_owned()],
                non_goals: vec!["No execution".to_owned()],
                required_commands: vec!["cargo test -p demo".to_owned()],
                acceptance_tests: vec!["occupancy proof passes".to_owned()],
                known_holes: Vec::new(),
                execution_budget: "one bounded action".to_owned(),
                source_artifact_hash: "a".repeat(64),
            },
        )?;
        assert_eq!(compiled.objective, objective.objective);
        Ok(())
    }

    #[test]
    fn failed_execution_compiles_only_a_dependency_bounded_repair()
    -> Result<(), Box<dyn std::error::Error>> {
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let packet = ActionPacket {
            packet: node("blueprint.packet.repair")?,
            objective: node("blueprint.objective.repair")?,
            governing_terms: Vec::new(),
            requirements: vec![node("blueprint.requirement.repair")?],
            decisions: Vec::new(),
            affected_architecture: Vec::new(),
            allowed_paths: vec!["crates/demo/src/lib.rs".to_owned()],
            forbidden_paths: vec!["migrations".to_owned()],
            required_interfaces: vec!["Demo::run".to_owned()],
            invariants: vec!["preserve closure".to_owned()],
            non_goals: vec!["no autonomous retry".to_owned()],
            required_commands: vec!["cargo test -p demo".to_owned()],
            acceptance_tests: vec!["repair test".to_owned()],
            known_holes: Vec::new(),
            execution_budget: "one repair".to_owned(),
            reversibility: Reversibility::Reversible,
            source_artifact_hash: "a".repeat(64),
        };
        let record = ExecutionRecord {
            execution: node("blueprint.execution.repair")?,
            packet: packet.packet.clone(),
            baseline_commit: "baseline".to_owned(),
            worktree: "/tmp/repair".to_owned(),
            configuration: "bounded".to_owned(),
            allowed_paths: packet.allowed_paths.clone(),
            commands: packet.required_commands.clone(),
            candidate_commit: Some("candidate".to_owned()),
            validations: vec![ValidationResult {
                validator: "cargo-test".to_owned(),
                obligation: "repair test".to_owned(),
                passed: false,
                evidence: "failed deterministically".to_owned(),
            }],
            status: ExecutionStatus::Rejected,
            failure_class: Some(FailureClass::Validator),
        };
        let repair = compile_bounded_repair_objective(
            &record,
            &packet,
            node("blueprint.objective.repair.validator")?,
        )?;
        assert_eq!(repair.dependency_closure, packet.requirements);
        assert_eq!(repair.expected_repository_delta, packet.allowed_paths);

        let mut accepted = record;
        accepted.status = ExecutionStatus::Accepted;
        accepted.validations[0].passed = true;
        accepted.failure_class = None;
        assert!(
            compile_bounded_repair_objective(
                &accepted,
                &packet,
                node("blueprint.objective.no-repair")?,
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn persistent_loop_selects_ready_objective_and_honors_stop_reason()
    -> Result<(), Box<dyn std::error::Error>> {
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(blueprint_domain::NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let mut high = BuildObjective {
            objective: node("blueprint.objective.high")?,
            source_outcome: node("blueprint.outcome.high")?,
            proof_obligations: vec![node("blueprint.obligation.high")?],
            decisions: Vec::new(),
            architecture_change: Vec::new(),
            dependency_closure: vec![node("blueprint.obligation.high")?],
            expected_repository_delta: vec!["src/high.rs".to_owned()],
            completion_evidence: vec!["cargo test".to_owned()],
            reversibility: Reversibility::Reversible,
            priority: "z".to_owned(),
            risk: "bounded".to_owned(),
            status: ObjectiveStatus::Ready,
        };
        let low = BuildObjective {
            priority: "a".to_owned(),
            objective: node("blueprint.objective.low")?,
            source_outcome: node("blueprint.outcome.low")?,
            proof_obligations: vec![node("blueprint.obligation.low")?],
            decisions: Vec::new(),
            architecture_change: Vec::new(),
            dependency_closure: vec![node("blueprint.obligation.low")?],
            expected_repository_delta: vec!["src/low.rs".to_owned()],
            completion_evidence: vec!["cargo test".to_owned()],
            reversibility: Reversibility::Reversible,
            risk: "bounded".to_owned(),
            status: ObjectiveStatus::Ready,
        };
        let state = BuildLoopState {
            horizon: node("blueprint.horizon.demo")?,
            active_milestone: "m8".to_owned(),
            objectives: vec![low, high.clone()],
            executions: Vec::new(),
            stop_reason: None,
        };
        assert_eq!(
            select_ready_objective(&state)?,
            LoopDecision::Continue {
                objective: high.objective.clone()
            }
        );
        high.risk = "blocked".to_owned();
        let stopped = BuildLoopState {
            objectives: vec![high],
            ..state
        };
        assert_eq!(
            select_ready_objective(&stopped)?,
            LoopDecision::Stop {
                reason: LoopStopReason::NoReadyObjective
            }
        );
        Ok(())
    }

    #[test]
    fn continuation_revalidates_restart_state_and_consumes_each_cycle_once()
    -> Result<(), Box<dyn std::error::Error>> {
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let objective = BuildObjective {
            objective: node("blueprint.objective.restart")?,
            source_outcome: node("blueprint.outcome.restart")?,
            proof_obligations: vec![node("blueprint.obligation.restart")?],
            decisions: Vec::new(),
            architecture_change: Vec::new(),
            dependency_closure: vec![node("blueprint.obligation.restart")?],
            expected_repository_delta: vec!["src/restart.rs".to_owned()],
            completion_evidence: vec!["cargo test".to_owned()],
            reversibility: Reversibility::Reversible,
            priority: "bounded".to_owned(),
            risk: "bounded".to_owned(),
            status: ObjectiveStatus::Ready,
        };
        let state = BuildLoopState {
            horizon: node("blueprint.horizon.restart")?,
            active_milestone: "m8".to_owned(),
            objectives: vec![objective],
            executions: Vec::new(),
            stop_reason: None,
        };
        let first = prepare_continuation(&state, "cycle.1".to_owned())?;
        let second = prepare_continuation(&state, "cycle.2".to_owned())?;
        assert_eq!(first.decision, second.decision);
        assert_eq!(
            canonical_continuation_record_bytes(&first)?,
            canonical_continuation_record_bytes(&first)?
        );
        let (decision, consumed) = resume_continuation(&state, &first)?;
        assert_eq!(decision, first.decision);
        assert_eq!(consumed.status, ContinuationStatus::Consumed);
        assert!(resume_continuation(&state, &consumed).is_err());

        let (second_decision, second_consumed) = resume_continuation(&state, &second)?;
        assert_eq!(second_decision, second.decision);
        assert_eq!(second_consumed.status, ContinuationStatus::Consumed);
        assert!(resume_continuation(&state, &second_consumed).is_err());

        let mut stale = state.clone();
        stale.active_milestone = "m8-changed".to_owned();
        assert!(resume_continuation(&stale, &second).is_err());
        Ok(())
    }

    #[test]
    fn differential_corpus_accepts_identical_bytes_and_classifies_differences()
    -> Result<(), Box<dyn std::error::Error>> {
        let artifact = blueprint_domain::NodeRef {
            id: NodeId::new("blueprint.artifact.demo")?,
            version: TermVersion::new(1)?,
        };
        let bytes = b"stable".to_vec();
        let digest = super::lowercase_hex(&sha2::Sha256::digest(&bytes));
        let manifest = FrozenCorpusManifest {
            schema_version: 1,
            trusted_compiler: "m8".to_owned(),
            entries: vec![CorpusEntry {
                artifact: artifact.clone(),
                source: "corpus/demo.json".to_owned(),
                sha256: digest,
            }],
            manifest_hash: "a".repeat(64),
        };
        let same = compare_frozen_corpus(
            &manifest,
            "candidate-same",
            &[(artifact.clone(), bytes.clone())],
        );
        assert!(same.eligible_for_review);
        let changed = compare_frozen_corpus(
            &manifest,
            "candidate-changed",
            &[(artifact, b"changed".to_vec())],
        );
        assert!(!changed.eligible_for_review);
        assert_eq!(
            changed.differences[0].classification,
            "output_difference_requires_review"
        );
        Ok(())
    }

    #[test]
    fn trusted_validator_bridge_binds_manifest_and_report() -> Result<(), Box<dyn std::error::Error>>
    {
        let artifact = NodeRef {
            id: NodeId::new("blueprint.artifact.bridge")?,
            version: TermVersion::new(1)?,
        };
        let bytes = b"bridge fixture".to_vec();
        let manifest = build_frozen_corpus_manifest(
            "blueprint-m8-v0.9.0",
            &[(artifact.clone(), "bridge.json".to_owned(), bytes.clone())],
        )?;
        let report = compare_frozen_corpus(&manifest, "candidate-bridge", &[(artifact, bytes)]);
        let validator = compile_trusted_validator_artifact(&manifest, &report)?;
        assert!(validator.eligible_for_review);
        validate_trusted_validator_artifact(&manifest, &validator)?;
        let mut tampered = validator;
        tampered.artifact_hash = "f".repeat(64);
        assert!(validate_trusted_validator_artifact(&manifest, &tampered).is_err());
        Ok(())
    }

    #[test]
    fn workbench_projection_is_deterministic_and_preserves_provisional_state()
    -> Result<(), Box<dyn std::error::Error>> {
        let source = source(false)?;
        let graph_state = graph()?;
        let first = compile_workbench_projection(
            source.clone(),
            Some(graph_state.clone()),
            "1.0.14",
            "m10-operational-workbench",
        )?;
        let mut reordered_source = source;
        reordered_source.terms.reverse();
        reordered_source.goals.reverse();
        let mut reordered_graph = graph_state;
        reordered_graph.nodes.reverse();
        reordered_graph.edges.reverse();
        let second = compile_workbench_projection(
            reordered_source,
            Some(reordered_graph),
            "1.0.14",
            "m10-operational-workbench",
        )?;
        assert_eq!(
            canonical_workbench_projection_bytes(&first)?,
            canonical_workbench_projection_bytes(&second)?
        );
        assert_eq!(first.artifact_hash, second.artifact_hash);
        assert!(
            first.goal_compilations.iter().all(
                |goal| goal.semantic_closure.closure_claim == SemanticClosureClaim::Provisional
            )
        );
        Ok(())
    }

    #[test]
    fn workbench_projection_includes_optional_loop_state_deterministically()
    -> Result<(), Box<dyn std::error::Error>> {
        let state = BuildLoopState {
            horizon: NodeRef {
                id: NodeId::new("blueprint.horizon.projection")?,
                version: TermVersion::new(1)?,
            },
            active_milestone: "m10-operational-workbench".to_owned(),
            objectives: Vec::new(),
            executions: Vec::new(),
            stop_reason: Some(LoopStopReason::NoReadyObjective),
        };
        let projection = compile_workbench_projection_with_loop(
            source(false)?,
            None,
            Some(state.clone()),
            Vec::new(),
            "1.1.4",
            "m10-operational-workbench",
        )?;
        assert_eq!(projection.loop_state, Some(state));
        assert!(projection.application_evidence.is_empty());
        Ok(())
    }

    #[test]
    fn workbench_mutation_contract_accepts_and_rejects_without_side_effects()
    -> Result<(), Box<dyn std::error::Error>> {
        let operation = NodeRef {
            id: NodeId::new("blueprint.operation.activate-m10")?,
            version: TermVersion::new(1)?,
        };
        let target = NodeRef {
            id: NodeId::new("blueprint.milestone.m10")?,
            version: TermVersion::new(1)?,
        };
        let proposal = WorkbenchMutationProposal {
            schema_version: 1,
            operation: operation.clone(),
            target: target.clone(),
            mutation: WorkbenchMutation::SetActiveMilestone {
                milestone: "m10-operational-workbench".to_owned(),
            },
            source_artifact_hash: "a".repeat(64),
            rationale: "activate the compiled active milestone".to_owned(),
        };
        let accepted = evaluate_workbench_mutation(proposal.clone());
        assert_eq!(
            accepted.disposition,
            WorkbenchOperationDisposition::Accepted
        );
        assert_eq!(accepted.reason, None);

        let mut rejected_proposal = proposal;
        rejected_proposal.source_artifact_hash = "A".repeat(64);
        let rejected = evaluate_workbench_mutation(rejected_proposal.clone());
        assert_eq!(
            rejected.disposition,
            WorkbenchOperationDisposition::Rejected
        );
        assert_eq!(
            rejected.reason.as_deref(),
            Some("source_artifact_hash must be 64 lowercase hexadecimal characters")
        );
        assert_eq!(rejected.proposal, rejected_proposal);
        assert_eq!(operation.id.as_str(), "blueprint.operation.activate-m10");
        assert_eq!(target.id.as_str(), "blueprint.milestone.m10");
        Ok(())
    }

    #[test]
    fn authority_gate_applies_one_transition_and_rejects_stale_state()
    -> Result<(), Box<dyn std::error::Error>> {
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let objective = BuildObjective {
            objective: node("blueprint.objective.operation")?,
            source_outcome: node("blueprint.outcome.operation")?,
            proof_obligations: vec![node("blueprint.obligation.operation")?],
            decisions: Vec::new(),
            architecture_change: Vec::new(),
            dependency_closure: vec![node("blueprint.obligation.operation")?],
            expected_repository_delta: vec![".blueprint/loop/state-v1.json".to_owned()],
            completion_evidence: vec!["application evidence is persisted".to_owned()],
            reversibility: Reversibility::Reversible,
            priority: "bounded".to_owned(),
            risk: "low".to_owned(),
            status: ObjectiveStatus::Ready,
        };
        let state = BuildLoopState {
            horizon: node("blueprint.horizon.m10")?,
            active_milestone: "m10-operation-contract".to_owned(),
            objectives: vec![objective.clone()],
            executions: Vec::new(),
            stop_reason: None,
        };
        let proposal = WorkbenchMutationProposal {
            schema_version: 1,
            operation: node("blueprint.operation.packetize")?,
            target: objective.objective.clone(),
            mutation: WorkbenchMutation::SetObjectiveStatus {
                status: ObjectiveStatus::Packetized,
            },
            source_artifact_hash: build_loop_state_hash(&state)?,
            rationale: "packetize the accepted bounded objective".to_owned(),
        };
        let (applied, evidence) = apply_workbench_mutation(&state, proposal.clone())?;
        let applied = applied.ok_or("accepted transition was not applied")?;
        assert_eq!(applied.objectives[0].status, ObjectiveStatus::Packetized);
        assert_eq!(
            evidence.result.disposition,
            WorkbenchOperationDisposition::Accepted
        );
        let post_state_hash = evidence
            .post_state_hash
            .as_deref()
            .ok_or("accepted transition did not produce a post-state hash")?;
        assert_ne!(evidence.pre_state_hash, post_state_hash);

        let (stale_state, stale_evidence) = apply_workbench_mutation(&applied, proposal)?;
        assert!(stale_state.is_none());
        assert_eq!(
            stale_evidence.result.reason.as_deref(),
            Some("source_artifact_hash does not match current authoritative state")
        );
        assert!(stale_evidence.post_state_hash.is_none());
        assert_eq!(applied.objectives[0].status, ObjectiveStatus::Packetized);
        Ok(())
    }

    #[test]
    fn frozen_corpus_validation_binds_manifest_and_rejects_extra_output()
    -> Result<(), Box<dyn std::error::Error>> {
        let artifact = blueprint_domain::NodeRef {
            id: NodeId::new("blueprint.artifact.bound")?,
            version: TermVersion::new(1)?,
        };
        let mut manifest = FrozenCorpusManifest {
            schema_version: 1,
            trusted_compiler: "m8".to_owned(),
            entries: vec![CorpusEntry {
                artifact: artifact.clone(),
                source: "corpus/bound.json".to_owned(),
                sha256: "a".repeat(64),
            }],
            manifest_hash: String::new(),
        };
        let mut payload = manifest.clone();
        payload
            .entries
            .sort_by(|left, right| left.artifact.cmp(&right.artifact));
        manifest.manifest_hash =
            super::lowercase_hex(&sha2::Sha256::digest(serde_json::to_vec(&payload)?));
        validate_frozen_corpus_manifest(&manifest)?;
        let extra = blueprint_domain::NodeRef {
            id: NodeId::new("blueprint.artifact.extra")?,
            version: TermVersion::new(1)?,
        };
        let report = compare_frozen_corpus(
            &manifest,
            "candidate-extra",
            &[(artifact, vec![0]), (extra, vec![1])],
        );
        assert!(!report.eligible_for_review);
        assert_eq!(
            report.differences[0].classification,
            "output_difference_requires_review"
        );
        assert_eq!(
            report.differences[1].classification,
            "unexpected_candidate_artifact"
        );
        Ok(())
    }

    #[test]
    fn frozen_corpus_builder_is_order_independent_and_self_validating()
    -> Result<(), Box<dyn std::error::Error>> {
        let first = blueprint_domain::NodeRef {
            id: NodeId::new("blueprint.artifact.first")?,
            version: TermVersion::new(1)?,
        };
        let second = blueprint_domain::NodeRef {
            id: NodeId::new("blueprint.artifact.second")?,
            version: TermVersion::new(1)?,
        };
        let left = build_frozen_corpus_manifest(
            "blueprint-m8-v0.9.0",
            &[
                (second.clone(), "second.json".to_owned(), b"2".to_vec()),
                (first.clone(), "first.json".to_owned(), b"1".to_vec()),
            ],
        )?;
        let right = build_frozen_corpus_manifest(
            "blueprint-m8-v0.9.0",
            &[
                (first, "first.json".to_owned(), b"1".to_vec()),
                (second, "second.json".to_owned(), b"2".to_vec()),
            ],
        )?;
        assert_eq!(left, right);
        Ok(())
    }

    #[test]
    fn self_hosting_review_requires_clean_diff_rollback_and_protected_approval()
    -> Result<(), Box<dyn std::error::Error>> {
        let report = DifferentialReport {
            trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
            candidate_compiler: "candidate-commit".to_owned(),
            differences: Vec::new(),
            eligible_for_review: true,
        };
        let mut review = SelfHostingReview {
            trusted_compiler: report.trusted_compiler.clone(),
            candidate_compiler: report.candidate_compiler.clone(),
            corpus_manifest_hash: "a".repeat(64),
            differential: report,
            protected_subsystems: vec!["semantic-term-lifecycle".to_owned()],
            approval_evidence: None,
            rollback_reference: "blueprint-m8-v0.9.0".to_owned(),
            disposition: PromotionDisposition::ReviewRequired,
        };
        assert!(validate_self_hosting_review(&review).is_err());
        review.approval_evidence = Some("human approval record".to_owned());
        validate_self_hosting_review(&review)?;
        Ok(())
    }

    #[test]
    fn frozen_corpus_covers_all_m9_artifact_categories_deterministically()
    -> Result<(), Box<dyn std::error::Error>> {
        let categories = [
            ("blueprint.artifact.source", ".blueprint/goals/goal.md"),
            (
                "blueprint.artifact.goal",
                ".blueprint/compilations/goal.json",
            ),
            ("blueprint.artifact.graph", ".blueprint/graph/artifact.json"),
            (
                "blueprint.artifact.decision",
                ".blueprint/decisions/kernel.json",
            ),
            (
                "blueprint.artifact.action-packet",
                ".blueprint/actions/packet.json",
            ),
            (
                "blueprint.artifact.validator",
                ".blueprint/validations/result.json",
            ),
        ];
        let entries = categories
            .iter()
            .enumerate()
            .map(|(index, (id, source))| {
                Ok::<_, Box<dyn std::error::Error>>((
                    NodeRef {
                        id: NodeId::new(*id)?,
                        version: TermVersion::new(1)?,
                    },
                    (*source).to_owned(),
                    format!("trusted artifact {index}").into_bytes(),
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let manifest = build_frozen_corpus_manifest("blueprint-m8-v0.9.0", &entries)?;
        assert_eq!(manifest.entries.len(), categories.len());
        let candidate = entries
            .iter()
            .map(|(artifact, _, bytes)| (artifact.clone(), bytes.clone()))
            .collect::<Vec<_>>();
        let report = compare_frozen_corpus(&manifest, "blueprint-m9-candidate", &candidate);
        assert!(report.eligible_for_review);
        Ok(())
    }

    #[test]
    fn frozen_expected_artifacts_match_historical_hashes() -> Result<(), Box<dyn std::error::Error>>
    {
        let semantic = canonical_artifact_bytes(&compile_project(source(false)?, "0.1.0")?)?;
        let graph_state = graph()?;
        let graph_artifact = compile_graph(graph_state.clone(), "0.2.0")?;
        let graph = canonical_graph_artifact_bytes(&graph_artifact)?;
        let changed = NodeRef {
            id: NodeId::new("blueprint.term.upstream")?,
            version: TermVersion::new(1)?,
        };
        let invalidated = invalidate_transitively(&graph_state, &changed)?.graph;
        let invalidation = canonical_graph_artifact_bytes(&compile_graph(invalidated, "0.2.0")?)?;
        let decision = canonical_decision_kernel_bytes(&compile_chair_rental_decision()?)?;
        let node = |id: &str| {
            Ok::<_, Box<dyn std::error::Error>>(NodeRef {
                id: NodeId::new(id)?,
                version: TermVersion::new(1)?,
            })
        };
        let objective = BuildObjective {
            objective: node("blueprint.objective.historical")?,
            source_outcome: node("blueprint.outcome.historical")?,
            proof_obligations: vec![node("blueprint.obligation.historical")?],
            decisions: Vec::new(),
            architecture_change: Vec::new(),
            dependency_closure: vec![node("blueprint.obligation.historical")?],
            expected_repository_delta: vec!["crates/demo/src/lib.rs".to_owned()],
            completion_evidence: vec!["cargo test -p demo".to_owned()],
            reversibility: Reversibility::Reversible,
            priority: "central".to_owned(),
            risk: "bounded".to_owned(),
            status: ObjectiveStatus::Ready,
        };
        let packet = canonical_action_packet_bytes(&compile_action_packet(
            &objective,
            ActionPacketInput {
                governing_terms: vec![TermRef {
                    id: TermId::new("blueprint.action-packet")?,
                    version: TermVersion::new(1)?,
                }],
                packet: node("blueprint.packet.historical")?,
                allowed_paths: vec!["crates/demo/src/lib.rs".to_owned()],
                forbidden_paths: vec!["migrations".to_owned()],
                required_interfaces: vec!["Demo::run".to_owned()],
                invariants: vec!["No stale dependency is accepted".to_owned()],
                non_goals: vec!["No execution".to_owned()],
                required_commands: vec!["cargo test -p demo".to_owned()],
                acceptance_tests: vec!["historical proof passes".to_owned()],
                known_holes: Vec::new(),
                execution_budget: "one bounded action".to_owned(),
                source_artifact_hash: "a".repeat(64),
            },
        )?)?;
        let validator = serde_json::to_vec(&ValidationResult {
            validator: "historical-compile".to_owned(),
            obligation: "canonical output remains byte-identical".to_owned(),
            passed: true,
            evidence: "trusted corpus comparison passed".to_owned(),
        })?;
        let source_bytes = serde_json::to_vec(&source(false)?)?;
        let artifacts = [
            ("source", source_bytes),
            ("semantic", semantic),
            ("graph", graph),
            ("invalidation", invalidation),
            ("decision", decision),
            ("action-packet", packet),
            ("validator", validator),
        ];
        let expected = [
            (
                "source",
                "594599fb076ecf7062959f672e0f61ed407c476b70688c521ea0eadcc055329e",
            ),
            (
                "semantic",
                "f9c8352036bc6ac8c203bf968add8109aafe92c6b3404b0f8f746ce3e39f5453",
            ),
            (
                "graph",
                "2b571fea10c3189dc632bec58389527e181397e518c8608e568ac9376d21a33d",
            ),
            (
                "invalidation",
                "5d5e6359258bca65f6f671fd1edfce0b45b5eae12eb22a46cb5f5a3af458850b",
            ),
            (
                "decision",
                "230e2c59bde64dcf2347fb3d99555c11fdfb90664163250a03c08a17ebe04c8e",
            ),
            (
                "action-packet",
                "556a858cd6bec2d69f084fdec8af8a5952d1408fd18cf893c306bd24e75dcd8c",
            ),
            (
                "validator",
                "8e7feff14c9c8198e93d5ffa988a717328835242f95251f5477ec6870936b3f9",
            ),
        ];
        for ((category, bytes), (expected_category, expected_hash)) in
            artifacts.iter().zip(expected.iter())
        {
            assert_eq!(category, expected_category);
            let hash = lowercase_hex(&Sha256::digest(bytes));
            assert_eq!(
                hash, *expected_hash,
                "historical {category} artifact changed"
            );
        }
        Ok(())
    }

    #[test]
    fn every_frozen_category_mutation_is_reported_and_blocks_review()
    -> Result<(), Box<dyn std::error::Error>> {
        let categories = [
            ("source", ".blueprint/goals/goal.md"),
            ("goal", ".blueprint/compilations/goal.json"),
            ("graph", ".blueprint/graph/artifact.json"),
            ("decision", ".blueprint/decisions/kernel.json"),
            ("action-packet", ".blueprint/actions/packet.json"),
            ("validator", ".blueprint/validations/result.json"),
        ];
        let entries = categories
            .iter()
            .enumerate()
            .map(|(index, (category, source))| {
                Ok::<_, Box<dyn std::error::Error>>((
                    NodeRef {
                        id: NodeId::new(format!("blueprint.artifact.{category}"))?,
                        version: TermVersion::new(1)?,
                    },
                    (*source).to_owned(),
                    format!("trusted {category} artifact {index}").into_bytes(),
                ))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let manifest = build_frozen_corpus_manifest("trusted", &entries)?;
        let baseline = entries
            .iter()
            .map(|(artifact, _, bytes)| (artifact.clone(), bytes.clone()))
            .collect::<Vec<_>>();
        for (index, (artifact, _, _)) in entries.iter().enumerate() {
            let mut candidate = baseline.clone();
            candidate[index].1.push(b'!');
            let report = compare_frozen_corpus(&manifest, "candidate", &candidate);
            assert!(!report.eligible_for_review);
            assert_eq!(report.differences.len(), 1);
            assert_eq!(&report.differences[0].artifact, artifact);
            assert_eq!(
                report.differences[0].classification,
                "output_difference_requires_review"
            );
        }
        Ok(())
    }

    #[test]
    fn self_hosting_promotion_requires_explicit_human_transition()
    -> Result<(), Box<dyn std::error::Error>> {
        let review = SelfHostingReview {
            trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
            candidate_compiler: "candidate-commit".to_owned(),
            corpus_manifest_hash: "a".repeat(64),
            differential: DifferentialReport {
                trusted_compiler: "blueprint-m8-v0.9.0".to_owned(),
                candidate_compiler: "candidate-commit".to_owned(),
                differences: Vec::new(),
                eligible_for_review: true,
            },
            protected_subsystems: Vec::new(),
            approval_evidence: None,
            rollback_reference: "blueprint-m8-v0.9.0".to_owned(),
            disposition: PromotionDisposition::ReviewRequired,
        };
        validate_self_hosting_review(&review)?;
        let approved = authorize_self_hosting_promotion(
            review,
            "human approved candidate-commit after review".to_owned(),
        )?;
        assert_eq!(approved.disposition, PromotionDisposition::HumanApproved);
        assert!(approved.approval_evidence.is_some());
        let promotion = record_self_hosting_promotion(
            approved,
            "candidate-commit-sha".to_owned(),
            "blueprint-m9-v1.0.7".to_owned(),
            "b".repeat(64),
        )?;
        assert_eq!(
            promotion.status,
            blueprint_domain::PromotionStatus::Prepared
        );
        let promoted = promote_self_hosting_promotion(promotion)?;
        assert_eq!(promoted.status, blueprint_domain::PromotionStatus::Promoted);
        let rolled_back = rollback_self_hosting_promotion(promoted)?;
        assert_eq!(
            rolled_back.status,
            blueprint_domain::PromotionStatus::RolledBack
        );
        Ok(())
    }

    #[test]
    fn resolution_packet_is_bounded_and_recommendation_is_traceable()
    -> Result<(), Box<dyn std::error::Error>> {
        let graph = graph()?;
        let dependency_root = graph.nodes[0].reference();
        let budget = ResolutionBudget {
            max_tokens: 10_000,
            max_wall_clock_seconds: 60,
            max_tool_calls: 4,
            max_external_cost_minor: 100,
        };
        let packet = ResolutionPacket {
            question: QuestionId::new("blueprint.question.resolution")?,
            why_it_matters: "Controls a downstream decision".to_owned(),
            affected_dependency_cone: dependency_cone(&graph, &dependency_root)?,
            dependency_root,
            question_class: ResolutionQuestionClass::Technical,
            required_authority: ResolutionAuthority::Evidence,
            evidence_sought: vec!["vendor documentation".to_owned()],
            evidence_obtained: vec!["versioned test result".to_owned()],
            candidate_resolutions: vec!["use bounded adapter".to_owned()],
            counterexamples: Vec::new(),
            consequences: vec!["one interface changes".to_owned()],
            unresolved_uncertainty: Vec::new(),
            budget: budget.clone(),
            compute_consumed: ResolutionBudget {
                max_tokens: 100,
                max_wall_clock_seconds: 1,
                max_tool_calls: 1,
                max_external_cost_minor: 0,
            },
            recommended_resolution: Some("use bounded adapter".to_owned()),
            disposition: ResolutionDisposition::Recommended,
            stopped_dimensions: Vec::new(),
            escalation_requirement: None,
            requested_human_action: ResolutionHumanAction::Confirm,
        };
        validate_resolution_packet_dependency_cone(&packet, &graph)?;
        assert_eq!(
            canonical_resolution_packet_bytes(&packet, &graph)?,
            canonical_resolution_packet_bytes(&packet, &graph)?
        );
        let mut invalid = packet;
        invalid.recommended_resolution = Some("unlisted answer".to_owned());
        assert!(validate_resolution_packet(&invalid).is_err());

        let mut exhausted = invalid;
        exhausted.recommended_resolution = None;
        exhausted.compute_consumed.max_tokens = exhausted.budget.max_tokens;
        exhausted.disposition = ResolutionDisposition::BudgetStopped;
        exhausted.stopped_dimensions = vec![ResolutionBudgetDimension::Tokens];
        assert!(validate_resolution_packet_dependency_cone(&exhausted, &graph).is_ok());

        let mut guessed_cone = exhausted;
        guessed_cone.affected_dependency_cone.clear();
        assert!(validate_resolution_packet_dependency_cone(&guessed_cone, &graph).is_err());

        let mut escalated = guessed_cone;
        escalated.affected_dependency_cone = dependency_cone(&graph, &escalated.dependency_root)?;
        escalated.compute_consumed.max_tokens = 1;
        escalated.disposition = ResolutionDisposition::Escalated;
        escalated.stopped_dimensions.clear();
        escalated.escalation_requirement = Some("obtain human authority".to_owned());
        assert!(validate_resolution_packet_dependency_cone(&escalated, &graph).is_ok());
        Ok(())
    }

    #[test]
    fn intent_frame_preserves_caveat_and_requires_proof() -> Result<(), Box<dyn std::error::Error>>
    {
        let frame = IntentFrame {
            id: IntentFrameId::new("blueprint.intent.caveat")?,
            source: IntentSourceReference {
                source_id: "blueprint.session.test".to_owned(),
                context_id: "turn.1".to_owned(),
            },
            lineage: IntentLineage::Root,
            source_text: "Engineering should produce proof; novel truth needs an experiment."
                .to_owned(),
            speech_act: IntentSpeechAct::Caveat,
            target_capability: "compile empirical resolution".to_owned(),
            epistemic_status: IntentEpistemicStatus::Caveated,
            scope_change: IntentScopeChange::Narrow,
            expected_output: IntentExpectedOutput::EvidencePlan,
            proof_requirement: IntentProofRequirement::Empirical,
            proof_obligations: vec!["record an observation from the bounded experiment".to_owned()],
        };
        validate_intent_frame(&frame)?;
        let bytes = canonical_intent_frame_bytes(&frame)?;
        assert!(std::str::from_utf8(&bytes)?.contains("Caveat"));

        let mut missing_proof = frame;
        missing_proof.proof_obligations.clear();
        assert!(validate_intent_frame(&missing_proof).is_err());
        Ok(())
    }

    #[test]
    fn correction_lineage_invalidates_only_its_cone_and_blocks_stale_objectives()
    -> Result<(), Box<dyn std::error::Error>> {
        let graph = graph()?;
        let root = graph.nodes[0].reference();
        let affected_goal = graph.nodes[1].reference();
        let affected_decision = graph.nodes[2].reference();
        let unaffected = graph.nodes[3].reference();
        let prior_id = IntentFrameId::new("blueprint.intent.prior")?;
        let response_id = IntentFrameId::new("blueprint.intent.response")?;
        let correction_id = IntentFrameId::new("blueprint.intent.correction")?;
        let source = |context_id: &str| IntentSourceReference {
            source_id: "blueprint.session.test".to_owned(),
            context_id: context_id.to_owned(),
        };
        let prior = IntentFrame {
            id: prior_id.clone(),
            source: source("turn.1"),
            lineage: IntentLineage::Root,
            source_text: "Compile the original outcome.".to_owned(),
            speech_act: IntentSpeechAct::Request,
            target_capability: "compile an outcome".to_owned(),
            epistemic_status: IntentEpistemicStatus::Requested,
            scope_change: IntentScopeChange::None,
            expected_output: IntentExpectedOutput::Decision,
            proof_requirement: IntentProofRequirement::None,
            proof_obligations: Vec::new(),
        };
        let response = IntentFrame {
            id: response_id.clone(),
            source: source("turn.2"),
            lineage: IntentLineage::RespondsTo {
                prior_frame: prior_id.clone(),
            },
            source_text: "Add context without replacing the outcome.".to_owned(),
            speech_act: IntentSpeechAct::Caveat,
            target_capability: "compile an outcome".to_owned(),
            epistemic_status: IntentEpistemicStatus::Caveated,
            scope_change: IntentScopeChange::Narrow,
            expected_output: IntentExpectedOutput::Decision,
            proof_requirement: IntentProofRequirement::None,
            proof_obligations: Vec::new(),
        };
        let correction = IntentFrame {
            id: correction_id.clone(),
            source: source("turn.3"),
            lineage: IntentLineage::Supersedes {
                prior_frame: prior_id.clone(),
                invalidation_root: root,
            },
            source_text: "Replace the original outcome with the corrected outcome.".to_owned(),
            speech_act: IntentSpeechAct::Correction,
            target_capability: "compile the corrected outcome".to_owned(),
            epistemic_status: IntentEpistemicStatus::Requested,
            scope_change: IntentScopeChange::Supersede,
            expected_output: IntentExpectedOutput::Decision,
            proof_requirement: IntentProofRequirement::Deterministic,
            proof_obligations: vec!["stale dependents are rejected".to_owned()],
        };
        let frames = vec![prior, response, correction];
        validate_intent_frame_set(&frames)?;
        let bytes = canonical_intent_frame_bytes(&frames[2])?;
        assert!(std::str::from_utf8(&bytes)?.contains("turn.3"));
        assert!(std::str::from_utf8(&bytes)?.contains("Supersedes"));

        assert!(matches!(
            invalidate_intent_correction(&frames, &response_id, &graph),
            Err(EngineError::NotIntentCorrection(_))
        ));
        let result = invalidate_intent_correction(&frames, &correction_id, &graph)?;
        assert_eq!(result.superseded_frame, prior_id);
        assert_eq!(
            result.invalidation.stale_nodes,
            vec![affected_decision, affected_goal.clone()]
        );
        assert!(
            validate_intent_objective_targets(&result.invalidation.graph, &[affected_goal])
                .is_err()
        );
        assert!(
            validate_intent_objective_targets(&result.invalidation.graph, &[unaffected]).is_ok()
        );
        let mut reordered_graph = graph.clone();
        reordered_graph.nodes.reverse();
        reordered_graph.edges.reverse();
        let reordered = invalidate_intent_correction(&frames, &correction_id, &reordered_graph)?;
        let canonical = canonical_graph_artifact_bytes(&compile_graph(
            result.invalidation.graph.clone(),
            "0.3.0",
        )?)?;
        let reordered_canonical =
            canonical_graph_artifact_bytes(&compile_graph(reordered.invalidation.graph, "0.3.0")?)?;
        assert_eq!(canonical, reordered_canonical);

        let mut dangling = frames;
        dangling[1].lineage = IntentLineage::RespondsTo {
            prior_frame: IntentFrameId::new("blueprint.intent.missing")?,
        };
        assert!(matches!(
            validate_intent_frame_set(&dangling),
            Err(EngineError::UnknownIntentFrame(_))
        ));
        Ok(())
    }

    #[test]
    fn controlled_inventory_covers_source_and_mechanically_gates_unknowns_and_claims()
    -> Result<(), Box<dyn std::error::Error>> {
        let term = TermRef {
            id: TermId::new("language.semantic-term")?,
            version: TermVersion::new(1)?,
        };
        let controlled = ControlledGoalSource {
            id: GoalId::new("blueprint.goal.controlled-inventory")?,
            version: TermVersion::new(1)?,
            segments: vec![
                ControlledSourceSegment {
                    text: "Context: ".to_owned(),
                    kind: ControlledSourceSegmentKind::Context,
                },
                ControlledSourceSegment {
                    text: "resolved decision".to_owned(),
                    kind: ControlledSourceSegmentKind::Decision {
                        blocking: true,
                        term: Some(term.clone()),
                    },
                },
                ControlledSourceSegment {
                    text: "; unresolved decision".to_owned(),
                    kind: ControlledSourceSegmentKind::Decision {
                        blocking: true,
                        term: None,
                    },
                },
                ControlledSourceSegment {
                    text: "; nonblocking unsupported claim".to_owned(),
                    kind: ControlledSourceSegmentKind::Claim {
                        blocking: false,
                        term: Some(term.clone()),
                        evidence: ClaimEvidenceState::Missing,
                    },
                },
            ],
        };
        let first = compile_controlled_goal_source(&controlled, std::slice::from_ref(&term))?;
        let second = compile_controlled_goal_source(&controlled, std::slice::from_ref(&term))?;
        assert_eq!(
            first.source_text,
            "Context: resolved decision; unresolved decision; nonblocking unsupported claim"
        );
        assert_eq!(
            first.semantic_closure.inventory_status,
            SemanticInventoryStatus::Complete
        );
        assert_eq!(first.semantic_holes.len(), 1);
        assert_eq!(first.readiness, ControlledGoalReadiness::BlockedByMeaning);
        assert_eq!(
            first.claim_admissions[0].disposition,
            ClaimAdmissionDisposition::Downgraded
        );
        assert_eq!(
            canonical_controlled_goal_compilation_bytes(&first)?,
            canonical_controlled_goal_compilation_bytes(&second)?
        );

        let mut evidence_blocked = controlled.clone();
        evidence_blocked.segments[2].kind = ControlledSourceSegmentKind::Decision {
            blocking: true,
            term: Some(term.clone()),
        };
        evidence_blocked.segments.push(ControlledSourceSegment {
            text: "; blocking unsupported claim".to_owned(),
            kind: ControlledSourceSegmentKind::Claim {
                blocking: true,
                term: Some(term.clone()),
                evidence: ClaimEvidenceState::Missing,
            },
        });
        let evidence_result =
            compile_controlled_goal_source(&evidence_blocked, std::slice::from_ref(&term))?;
        assert_eq!(evidence_result.semantic_holes.len(), 0);
        assert_eq!(
            evidence_result.readiness,
            ControlledGoalReadiness::BlockedByEvidence
        );
        assert_eq!(
            evidence_result.claim_admissions[1].disposition,
            ClaimAdmissionDisposition::Rejected
        );

        let mut empty_segment = controlled;
        empty_segment.segments[0].text.clear();
        assert!(
            compile_controlled_goal_source(&empty_segment, std::slice::from_ref(&term)).is_err()
        );
        Ok(())
    }

    #[test]
    fn typed_evidence_requires_provenance_qualification_and_observation_state()
    -> Result<(), Box<dyn std::error::Error>> {
        let requirement = ClaimEvidenceRequirement {
            claim: "chair occupancy is current".to_owned(),
            minimum_authority: EvidenceAuthority::Authoritative,
            minimum_freshness: EvidenceFreshness::Current,
            minimum_reliability: EvidenceReliability::Verified,
            observation_requirement: ObservationRequirement::ObservedOnly,
        };
        let evidence = QualifiedEvidenceRecord {
            id: NodeRef {
                id: NodeId::new("blueprint.evidence.occupancy")?,
                version: TermVersion::new(1)?,
            },
            source: "studio.current-occupancy-export".to_owned(),
            statement: "Chair one is occupied today.".to_owned(),
            authority: EvidenceAuthority::Authoritative,
            freshness: EvidenceFreshness::Current,
            reliability: EvidenceReliability::Verified,
            observation: EvidenceObservationState::Observed,
        };
        assert!(qualify_evidence(&requirement, &evidence)?.admitted);
        let mut inferred = evidence;
        inferred.source.clear();
        inferred.authority = EvidenceAuthority::Delegated;
        inferred.freshness = EvidenceFreshness::Historical;
        inferred.reliability = EvidenceReliability::Limited;
        inferred.observation = EvidenceObservationState::Inferred;
        let rejected = qualify_evidence(&requirement, &inferred)?;
        assert!(!rejected.admitted);
        assert_eq!(
            rejected.failures,
            vec![
                EvidenceQualificationFailure::MissingProvenance,
                EvidenceQualificationFailure::InsufficientAuthority,
                EvidenceQualificationFailure::InsufficientFreshness,
                EvidenceQualificationFailure::InsufficientReliability,
                EvidenceQualificationFailure::ObservationStateMismatch,
            ]
        );
        Ok(())
    }

    #[test]
    fn novel_claim_lifecycle_requires_bounded_provenance_and_preserves_terminal_outcomes()
    -> Result<(), Box<dyn std::error::Error>> {
        let experiment = BoundedExperiment {
            permitted_actions: vec!["run fixture once".to_owned()],
            resource_limit: "one deterministic fixture".to_owned(),
            observation_rule: "compare output to the predeclared prediction".to_owned(),
            stop_condition: "one fixture result".to_owned(),
        };
        let base = NovelClaimLifecycle {
            hypothesis: "the compiler retains explicit escalation".to_owned(),
            predicted_observation: "the fixture emits an escalation".to_owned(),
            falsification_condition: "the fixture accepts inconclusive evidence".to_owned(),
            experiment_id: "fixture.novel-claim.1".to_owned(),
            experiment,
            observation_experiment_id: "fixture.novel-claim.1".to_owned(),
            observation: ExperimentObservation::MatchesPrediction,
            escalation_requirement: None,
        };
        assert_eq!(verify_novel_claim(&base)?, NovelClaimDisposition::Accepted);

        let mut falsified = base.clone();
        falsified.observation = ExperimentObservation::Falsifies;
        assert_eq!(
            verify_novel_claim(&falsified)?,
            NovelClaimDisposition::Rejected
        );

        let mut inconclusive = base.clone();
        inconclusive.observation = ExperimentObservation::Inconclusive;
        inconclusive.escalation_requirement =
            Some("obtain a second authoritative fixture".to_owned());
        assert_eq!(
            verify_novel_claim(&inconclusive)?,
            NovelClaimDisposition::Escalated
        );

        inconclusive.escalation_requirement = None;
        assert!(verify_novel_claim(&inconclusive).is_err());

        let mut mismatched_provenance = base.clone();
        mismatched_provenance.observation_experiment_id = "fixture.novel-claim.2".to_owned();
        assert!(verify_novel_claim(&mismatched_provenance).is_err());

        let mut unbounded = base;
        unbounded.experiment.permitted_actions.clear();
        assert!(verify_novel_claim(&unbounded).is_err());
        Ok(())
    }
}
