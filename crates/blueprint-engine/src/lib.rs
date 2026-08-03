//! Replaceable compile-time passes and deterministic M0 artifact formation.

use blueprint_domain::{
    GoalCompilation, GoalId, GoalReadiness, HoleReason, PassId, ProjectSource, ResolvedPhrase,
    SemanticClosure, SemanticClosureClaim, SemanticHole, SemanticInventoryStatus, SemanticTerm,
    TermId, TermVersion,
};
use blueprint_validation::{ValidationError, validate_goals, validate_registry};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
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
        CompilationState, CompilerContext, CompilerPass, CompilerPipeline, EngineError, PassError,
        PassOutput, canonical_artifact_bytes, compile_project,
    };
    use blueprint_domain::{
        DecisionPhrase, GoalId, GoalReadiness, GoalSource, GoalStatus, PassId, ProjectSource,
        SemanticClosureClaim, SemanticInventoryStatus, SemanticTerm, TermId, TermRef, TermStatus,
        TermVersion,
    };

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
}
