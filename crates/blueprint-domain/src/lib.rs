//! Typed, host-independent state for Blueprint Compiler M0.

use core::fmt;
use core::str::FromStr;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;

/// Failure to construct a domain identifier from raw text.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum IdentifierError {
    /// The identifier was empty.
    #[error("identifier must not be empty")]
    Empty,
    /// The identifier did not satisfy its registered lexical form.
    #[error("invalid {kind} identifier `{value}`")]
    InvalidFormat {
        /// Identifier category whose grammar was violated.
        kind: &'static str,
        /// Rejected raw value.
        value: String,
    },
}

/// Stable semantic-term identity.
///
/// Values are lowercase, dot-separated segments. Each segment begins with an
/// ASCII letter or digit and continues with ASCII letters, digits, or hyphens.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TermId(String);

impl TermId {
    /// Validates and constructs a term identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_hierarchical_id("term", &value)?;
        Ok(Self(value))
    }

    /// Returns the canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TermId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for TermId {
    type Err = IdentifierError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for TermId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TermId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Stable desired-outcome identity with the same grammar as [`TermId`].
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct GoalId(String);

impl GoalId {
    /// Validates and constructs a goal identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_hierarchical_id("goal", &value)?;
        Ok(Self(value))
    }

    /// Returns the canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for GoalId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for GoalId {
    type Err = IdentifierError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for GoalId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for GoalId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Stable identity for one deterministic blocking question.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct QuestionId(String);

impl QuestionId {
    /// Validates and constructs a question identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_hierarchical_id("question", &value)?;
        Ok(Self(value))
    }

    /// Returns the canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for QuestionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for QuestionId {
    type Err = IdentifierError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for QuestionId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for QuestionId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Stable identity for one addressable intent frame.
///
/// The identifier is deliberately distinct from graph-node identities: a
/// frame records source-language lineage, while a graph node records compiled
/// project state that may be invalidated by that lineage.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct IntentFrameId(String);

impl IntentFrameId {
    /// Validates and constructs an intent-frame identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_hierarchical_id("intent frame", &value)?;
        Ok(Self(value))
    }

    /// Returns the canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for IntentFrameId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for IntentFrameId {
    type Err = IdentifierError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for IntentFrameId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for IntentFrameId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Stable compiler-pass identity.
///
/// Values contain lowercase ASCII letters, digits, and single hyphen-separated
/// words. This keeps pass order and duplicate detection inspectable.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PassId(String);

impl PassId {
    /// Validates and constructs a compiler-pass identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        if value.is_empty() {
            return Err(IdentifierError::Empty);
        }
        let valid = value
            .split('-')
            .all(|segment| !segment.is_empty() && segment.chars().all(is_lower_alphanumeric));
        if !valid {
            return Err(IdentifierError::InvalidFormat {
                kind: "pass",
                value,
            });
        }
        Ok(Self(value))
    }

    /// Returns the canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PassId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Serialize for PassId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

/// Positive semantic-source version.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct TermVersion(u32);

impl TermVersion {
    /// Constructs a positive version.
    pub fn new(value: u32) -> Result<Self, VersionError> {
        if value == 0 {
            return Err(VersionError::Zero);
        }
        Ok(Self(value))
    }

    /// Returns the numeric version.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl fmt::Display for TermVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl<'de> Deserialize<'de> for TermVersion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = u32::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Failure to construct a positive source version.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum VersionError {
    /// Version zero has no registered meaning.
    #[error("version must be greater than zero")]
    Zero,
}

/// Lifecycle status of a semantic term in M0.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TermStatus {
    /// Meaning may still change before it controls implementation.
    Draft,
    /// Meaning is immutable at this ID and version.
    Locked,
}

/// Lifecycle status of a desired outcome in M0.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum GoalStatus {
    /// Source may be compiled but is not itself accepted implementation.
    Draft,
}

/// Exact identity of a governing semantic term.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct TermRef {
    /// Stable semantic term ID.
    pub id: TermId,
    /// Exact registered term version.
    pub version: TermVersion,
}

/// Human-readable semantic source with all M0-required definition fields.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SemanticTerm {
    /// Stable semantic term ID.
    pub id: TermId,
    /// Positive semantic term version.
    pub version: TermVersion,
    /// Draft or immutable lifecycle status.
    pub status: TermStatus,
    /// Non-empty contexts in which the meaning is valid.
    pub scope: Vec<String>,
    /// Human-readable registered name.
    pub title: String,
    /// Positive meaning of the term.
    pub definition: String,
    /// Required boundaries that are not instances of the term.
    pub exclusions: Vec<String>,
    /// Required consequences of conforming use.
    pub implications: Vec<String>,
    /// Optional non-exhaustive conforming instances.
    pub examples: Vec<String>,
    /// Optional non-conforming instances.
    pub counterexamples: Vec<String>,
}

impl SemanticTerm {
    /// Returns the term's exact identity.
    #[must_use]
    pub fn reference(&self) -> TermRef {
        TermRef {
            id: self.id.clone(),
            version: self.version,
        }
    }
}

/// An explicitly inventoried phrase whose meaning can affect a goal decision.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DecisionPhrase {
    /// Exact source phrase, preserved for reconstruction.
    pub phrase: String,
    /// Whether failure to resolve the phrase blocks readiness.
    pub blocking: bool,
    /// Exact term meaning, or `None` when unresolved.
    pub term: Option<TermRef>,
}

/// Human-readable desired outcome and its declared semantic dependencies.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GoalSource {
    /// Stable desired-outcome ID.
    pub id: GoalId,
    /// Positive desired-outcome source version.
    pub version: TermVersion,
    /// M0 goal lifecycle status.
    pub status: GoalStatus,
    /// Human-readable outcome name.
    pub title: String,
    /// Observable outcome that must become trustworthy.
    pub outcome: String,
    /// Exact registered meanings governing the outcome.
    pub governing_terms: Vec<TermRef>,
    /// Explicit M0 decision-bearing phrase inventory.
    pub decision_phrases: Vec<DecisionPhrase>,
}

/// Model-independent reason an explicit phrase remained unresolved.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HoleReason {
    /// No term reference was supplied for the phrase.
    UnresolvedPhrase,
    /// The supplied exact term reference does not exist.
    UnknownTermReference,
}

/// Preserved unresolved meaning and its effect on an active goal.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SemanticHole {
    /// Goal whose readiness is affected.
    pub goal_id: GoalId,
    /// Exact source phrase whose meaning remains open.
    pub phrase: String,
    /// Whether this hole prevents implementation readiness.
    pub blocking: bool,
    /// Deterministic reason resolution failed.
    pub reason: HoleReason,
}

/// A decision-bearing phrase resolved to an exact registered meaning.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ResolvedPhrase {
    /// Exact source phrase.
    pub phrase: String,
    /// Exact registered meaning used by compilation.
    pub term: TermRef,
}

/// Evidence state for completeness of the inspected decision-phrase inventory.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticInventoryStatus {
    /// M0 has not proven that explicit phrase declarations cover every
    /// decision-bearing phrase in the goal.
    Incomplete,
    /// Controlled source segmentation proves every source byte was inventoried.
    Complete,
}

/// Strength of semantic-closure conclusion permitted by current evidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticClosureClaim {
    /// No unresolved meaning was found only within phrases the compiler knew
    /// to inspect; complete semantic closure is not claimed.
    Provisional,
    /// Complete controlled inventory found no unresolved decision-bearing meaning.
    Closed,
}

/// Goal-relative semantic-closure evidence kept separate from readiness.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SemanticClosure {
    /// Number of holes found within the explicitly inspected phrase inventory.
    pub detected_holes: u64,
    /// Whether exhaustive decision-phrase coverage has been proven.
    pub inventory_status: SemanticInventoryStatus,
    /// Closure conclusion justified by the inventory evidence.
    pub closure_claim: SemanticClosureClaim,
}

/// Deterministic M0 readiness state for a compiled goal.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalReadiness {
    /// No blocking semantic hole remains among declared phrases.
    ImplementationReady,
    /// At least one declared blocking phrase remains unresolved.
    BlockedByMeaning,
}

/// Reconstructable result of compiling one desired outcome.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GoalCompilation {
    /// Source goal ID.
    pub goal_id: GoalId,
    /// Source goal version.
    pub goal_version: TermVersion,
    /// Exact terms governing compilation.
    pub governing_terms: Vec<TermRef>,
    /// Declared phrases that resolved.
    pub resolved_phrases: Vec<ResolvedPhrase>,
    /// Declared phrases whose meanings remain open.
    pub semantic_holes: Vec<SemanticHole>,
    /// Bounded closure evidence that never treats parser coverage as semantic completeness.
    pub semantic_closure: SemanticClosure,
    /// Readiness derived solely from blocking holes.
    pub readiness: GoalReadiness,
}

/// One ordered, source-preserving segment in a controlled goal source.
///
/// Segment text is concatenated in source order; no separate raw-text field
/// exists that could contain uncovered bytes.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ControlledSourceSegment {
    /// Exact source text represented by this segment.
    pub text: String,
    /// Compiler-visible classification supplied by the controlled language.
    pub kind: ControlledSourceSegmentKind,
}

/// Closed segment classification for complete controlled-source inventory.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ControlledSourceSegmentKind {
    /// Source text that cannot control a compiled decision.
    Context,
    /// A decision-bearing phrase whose meaning may remain unresolved.
    Decision {
        /// Whether an unresolved meaning prevents controlled readiness.
        blocking: bool,
        /// Exact governing meaning, absent only while explicitly unresolved.
        term: Option<TermRef>,
    },
    /// A claim that may control compilation only after term and evidence gates.
    Claim {
        /// Whether missing evidence prevents controlled readiness.
        blocking: bool,
        /// Exact governing meaning, absent only while explicitly unresolved.
        term: Option<TermRef>,
        /// Presence state at this bounded admission boundary.
        evidence: ClaimEvidenceState,
    },
}

/// Bounded evidence-presence state for a claim admission decision.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimEvidenceState {
    /// The source declares evidence sufficient for this admission boundary.
    Qualifying,
    /// No qualifying evidence is declared; detailed assessment remains later work.
    Missing,
}

/// Controlled source whose complete text is reconstructable from segments.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ControlledGoalSource {
    /// Stable goal identity for inventory and admission results.
    pub id: GoalId,
    /// Positive controlled-source version.
    pub version: TermVersion,
    /// Complete ordered inventory of source text.
    pub segments: Vec<ControlledSourceSegment>,
}

/// Explicit result of applying the claim-evidence admission gate.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ClaimAdmissionDisposition {
    /// A resolved claim has qualifying evidence at this gate.
    Accepted,
    /// A non-blocking claim lacks evidence and remains non-authoritative residue.
    Downgraded,
    /// A blocking claim lacks evidence and rejects controlled readiness.
    Rejected,
    /// The claim's meaning is unresolved and is governed by the unknown gate.
    UnresolvedMeaning,
}

/// Provenance-bearing admission result for one claim segment.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ControlledClaimAdmission {
    /// Zero-based source order retained for reconstruction.
    pub segment_index: u64,
    /// Exact claim text from the controlled source.
    pub claim: String,
    /// Whether the claim's missing evidence blocks readiness.
    pub blocking: bool,
    /// Gate disposition that determines whether this claim can control state.
    pub disposition: ClaimAdmissionDisposition,
}

/// Readiness of a controlled goal after complete-inventory and epistemic gates.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ControlledGoalReadiness {
    /// All decision-bearing meanings resolve and every claim passes admission.
    Ready,
    /// A blocking unresolved meaning remains preserved as a semantic hole.
    BlockedByMeaning,
    /// A blocking claim lacks qualifying evidence.
    BlockedByEvidence,
}

/// Deterministic result of compiling one complete controlled-source inventory.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ControlledGoalCompilation {
    /// Source identity whose segments were compiled.
    pub goal_id: GoalId,
    /// Source version whose segments were compiled.
    pub goal_version: TermVersion,
    /// Exact text reconstructed by ordered segment concatenation.
    pub source_text: String,
    /// All resolved decision-bearing segments in source order.
    pub resolved_phrases: Vec<ResolvedPhrase>,
    /// Every unresolved decision-bearing segment preserved by the unknown gate.
    pub semantic_holes: Vec<SemanticHole>,
    /// Admission result for every claim segment.
    pub claim_admissions: Vec<ControlledClaimAdmission>,
    /// Complete coverage and closure conclusion for this controlled source.
    pub semantic_closure: SemanticClosure,
    /// Outcome of unknown and evidence gates.
    pub readiness: ControlledGoalReadiness,
}

/// One Codex-proposed decision-bearing phrase and optional exact term candidate.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SemanticCandidate {
    /// Exact phrase proposed for inspection.
    pub phrase: String,
    /// Whether an unresolved phrase blocks readiness.
    pub blocking: bool,
    /// Exact registered meaning candidate, or none when Codex proposes an unresolved phrase.
    pub term: Option<TermRef>,
}

/// Typed M2 proposal submitted through the lifecycle boundary.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GoalProposal {
    /// Stable desired-outcome identity.
    pub id: GoalId,
    /// Positive proposal version.
    pub version: TermVersion,
    /// Human-readable goal title.
    pub title: String,
    /// Desired observable outcome.
    pub outcome: String,
    /// Codex-proposed semantic candidates.
    pub candidates: Vec<SemanticCandidate>,
    /// Codex-proposed proof-obligation statements.
    pub proof_obligations: Vec<String>,
    /// Codex-proposed evidence requirements.
    pub evidence_requirements: Vec<String>,
    /// Codex-proposed failure states.
    pub failure_states: Vec<String>,
    /// Codex-proposed counterexamples.
    pub counterexamples: Vec<String>,
    /// Explicit assumptions retained for review.
    pub assumptions: Vec<String>,
}

/// Deterministic disposition of one semantic candidate.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CandidateDisposition {
    /// Exact registered term reference was accepted.
    Accepted,
    /// Candidate supplied an unknown exact term reference.
    RejectedCandidate,
    /// Phrase remains intentionally unresolved.
    PreservedHole,
}

/// Candidate disposition preserved in an M2 artifact.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CandidateResolution {
    /// Original phrase.
    pub phrase: String,
    /// Deterministic disposition.
    pub disposition: CandidateDisposition,
    /// Human-readable deterministic reason when not accepted.
    pub reason: Option<String>,
}

/// One deterministic question capable of changing one compiled goal state.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BlockingQuestion {
    /// Stable question identity.
    pub id: QuestionId,
    /// Goal whose state would change.
    pub goal_id: GoalId,
    /// Exact unresolved phrase.
    pub phrase: String,
    /// Focused question shown to the human.
    pub question: String,
    /// Exact registered candidates answerable for this phrase.
    pub candidate_terms: Vec<TermRef>,
}

/// A derived M2 record that remains a proposal until a later milestone accepts it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DerivedGoalRecord {
    /// Stable graph-shaped identity for the candidate record.
    pub node: NodeRef,
    /// Human-readable record title.
    pub title: String,
    /// Bounded candidate assertion.
    pub statement: String,
}

/// Provenance state for an M3 derivation or relationship.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DerivationProvenance {
    /// Produced by a deterministic compiler rule.
    Deterministic,
    /// Supplied directly by a human.
    HumanSupplied,
    /// Proposed by Codex and not yet accepted.
    CodexProposed,
    /// Accepted after validation.
    Accepted,
    /// Rejected after validation.
    Rejected,
    /// Meaning or evidence remains unresolved.
    Unresolved,
}

/// Qualitative confidence class for a derivation; this is not a probability.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DerivationConfidence {
    /// Rule output whose inputs and ordering are deterministic.
    Deterministic,
    /// Evidence supplied by an identified human authority.
    HumanAttested,
    /// Candidate reasoning requiring validation.
    Candidate,
    /// Insufficient evidence to classify the derivation.
    Unresolved,
}

/// Closed M3 record categories.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeProofKind {
    /// Source desired outcome.
    Outcome,
    /// Evidence needed to observe the outcome.
    EvidenceRequirement,
    /// Condition that must hold for the outcome to be trusted.
    ProofObligation,
    /// Property valid state must preserve.
    Invariant,
    /// Explicit way the outcome can fail.
    FailureState,
    /// Scenario capable of falsifying the outcome.
    Counterexample,
    /// Behaviour required to satisfy the obligation.
    RequiredBehaviour,
    /// Provenance record for a derivation.
    DerivationRecord,
}

/// One typed M3 record connecting an outcome to a reviewable claim.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OutcomeProofRecord {
    /// Stable graph-shaped record identity.
    pub node: NodeRef,
    /// Closed record category.
    pub kind: OutcomeProofKind,
    /// Human-readable title.
    pub title: String,
    /// Bounded claim represented by the record.
    pub statement: String,
    /// Governing semantic terms for the claim.
    pub governing_terms: Vec<TermRef>,
    /// Origin and validation state of the claim.
    pub provenance: DerivationProvenance,
    /// Non-numeric confidence class.
    pub confidence: DerivationConfidence,
}

/// Typed relationship between M3 records.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OutcomeProofRelationshipKind {
    /// An outcome requires a proof-bearing record.
    Requires,
    /// Evidence supports a proof-bearing record.
    Supports,
    /// An invariant constrains valid state.
    Constrains,
    /// A counterexample falsifies a claim.
    Falsifies,
    /// A derivation record explains a generated record.
    Derives,
}

/// Provenance-bearing edge in an M3 typed evidence account.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OutcomeProofRelationship {
    /// Stable source record identity.
    pub from: NodeRef,
    /// Stable target record identity.
    pub to: NodeRef,
    /// Closed relationship kind.
    pub kind: OutcomeProofRelationshipKind,
    /// Why this edge exists.
    pub provenance: DerivationProvenance,
}

/// Deterministic M3 contract for an outcome and its proof-bearing records.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OutcomeProofContract {
    /// Contract schema version.
    pub schema_version: u32,
    /// Compiler version included in the contract identity.
    pub compiler_version: String,
    /// Source goal identity and version.
    pub goal: NodeRef,
    /// Governing terms for the source outcome.
    pub governing_terms: Vec<TermRef>,
    /// Typed outcome and proof records in canonical order.
    pub records: Vec<OutcomeProofRecord>,
    /// Provenance-bearing relationships between records.
    pub relationships: Vec<OutcomeProofRelationship>,
    /// Explicit unresolved semantic or evidence claims.
    pub unresolved: Vec<String>,
    /// Lowercase SHA-256 of canonical payload excluding this field.
    pub artifact_hash: String,
}

/// Stable identity for one compiled decision.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DecisionId(String);

impl DecisionId {
    /// Validates and constructs a decision identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_hierarchical_id("decision", &value)?;
        Ok(Self(value))
    }

    /// Returns canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DecisionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Serialize for DecisionId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for DecisionId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Self::new(String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

/// Main decision lifecycle state.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionLifecycle {
    /// Decision has been discovered but not framed.
    Discovered,
    /// Scope and kernel are being framed.
    Framing,
    /// Meaning prevents further work.
    BlockedByMeaning,
    /// Alternatives are being enumerated.
    ExploringAlternatives,
    /// Valid alternatives are being compared.
    Evaluating,
    /// A selection has been compiled.
    Compiled,
    /// Selection has been implemented by a later milestone.
    Implemented,
    /// Implementation is under validation.
    Validating,
    /// Implementation has passed validation.
    Validated,
}

/// Side state that supersedes the main decision lifecycle.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionSideState {
    /// Governing meaning changed and prior work is stale.
    Invalidated,
    /// A newer decision replaced this one.
    Superseded,
    /// The decision was rejected.
    Rejected,
}

/// Ordered authority class supplied for one evidence record.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceAuthority {
    /// The source cannot support an admitted claim.
    Untrusted,
    /// The source is authorized only through a declared delegation.
    Delegated,
    /// The source is authoritative for its declared claim scope.
    Authoritative,
}

/// Ordered temporal state used by evidence qualification.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceFreshness {
    /// The evidence is retained but does not meet a currentness requirement.
    Historical,
    /// The evidence meets the supplied currentness requirement.
    Current,
}

/// Ordered qualitative evidence-quality class without numeric confidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceReliability {
    /// The evidence cannot support admission.
    Insufficient,
    /// The evidence supports only requirements accepting limited quality.
    Limited,
    /// The evidence meets a verified quality threshold.
    Verified,
}

/// Distinguishes direct observation from an inference derived from evidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceObservationState {
    /// The stated value is directly present in the evidence source.
    Observed,
    /// The stated value was derived from evidence, rules, or another claim.
    Inferred,
}

/// Required observation state for admitting a claim.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationRequirement {
    /// Only direct observations may admit the claim.
    ObservedOnly,
    /// Either direct observation or explicitly marked inference may admit it.
    ObservedOrInferred,
}

/// One provenance-bearing evidence record presented for claim qualification.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct QualifiedEvidenceRecord {
    /// Stable evidence identity retained in the qualification result.
    pub id: NodeRef,
    /// Inspectable source reference establishing provenance.
    pub source: String,
    /// Bounded statement directly observed or inferred from the source.
    pub statement: String,
    /// Authorization class supplied for the source.
    pub authority: EvidenceAuthority,
    /// Currentness state supplied for the evidence.
    pub freshness: EvidenceFreshness,
    /// Qualitative quality class supplied for the evidence.
    pub reliability: EvidenceReliability,
    /// Whether the statement is observed or inferred.
    pub observation: EvidenceObservationState,
}

/// Explicit qualification requirements for one compiler claim.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ClaimEvidenceRequirement {
    /// Bounded claim that cannot control compilation until admitted.
    pub claim: String,
    /// Minimum source authority required for this claim.
    pub minimum_authority: EvidenceAuthority,
    /// Minimum freshness required for this claim.
    pub minimum_freshness: EvidenceFreshness,
    /// Minimum reliability required for this claim.
    pub minimum_reliability: EvidenceReliability,
    /// Whether inference is permitted for this claim.
    pub observation_requirement: ObservationRequirement,
}

/// Deterministic reason a record could not admit a claim.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceQualificationFailure {
    /// The source reference is absent and provenance cannot be reconstructed.
    MissingProvenance,
    /// The supplied source authority is below the claim requirement.
    InsufficientAuthority,
    /// The supplied evidence freshness is below the claim requirement.
    InsufficientFreshness,
    /// The supplied evidence reliability is below the claim requirement.
    InsufficientReliability,
    /// An inferred state was offered for an observed-only claim.
    ObservationStateMismatch,
}

/// Evidence-admission result retained before a claim can control compilation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct EvidenceQualification {
    /// Claim requirement evaluated by this result.
    pub claim: String,
    /// Exact evidence identity evaluated for the claim.
    pub evidence: NodeRef,
    /// Whether this record may admit the claim.
    pub admitted: bool,
    /// Every deterministic failed qualification dimension in canonical order.
    pub failures: Vec<EvidenceQualificationFailure>,
}

/// Classification of a bounded experiment observation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExperimentObservation {
    /// The observation matches the predeclared prediction.
    MatchesPrediction,
    /// The observation satisfies the predeclared falsification condition.
    Falsifies,
    /// The experiment produced no decisive observation.
    Inconclusive,
}

/// Terminal verification disposition for one novel claim.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NovelClaimDisposition {
    /// The retained observation matches a verified bounded experiment prediction.
    Accepted,
    /// The retained observation satisfies the experiment's falsification condition.
    Rejected,
    /// Available bounded evidence is inconclusive and names its required next input.
    Escalated,
}

/// Finite controls fixed before a novel-claim experiment produces an observation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BoundedExperiment {
    /// Only actions explicitly listed here are permitted by the experiment.
    pub permitted_actions: Vec<String>,
    /// Finite resource limit assigned before the experiment starts.
    pub resource_limit: String,
    /// Predeclared rule that classifies a produced observation.
    pub observation_rule: String,
    /// Predeclared condition that ends the experiment.
    pub stop_condition: String,
}

/// Pure, bounded lifecycle input for a falsifiable novel claim.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NovelClaimLifecycle {
    /// Proposed claim, not accepted evidence.
    pub hypothesis: String,
    /// Predeclared matching observation.
    pub predicted_observation: String,
    /// Predeclared condition that rejects the hypothesis.
    pub falsification_condition: String,
    /// Stable identity of the one bounded experiment that tests this hypothesis.
    pub experiment_id: String,
    /// Finite experiment controls retained before observation.
    pub experiment: BoundedExperiment,
    /// Experiment identity retained with the observation provenance.
    pub observation_experiment_id: String,
    /// Retained experiment observation.
    pub observation: ExperimentObservation,
    /// Required next evidence or authority when the result is inconclusive.
    pub escalation_requirement: Option<String>,
}

/// Evidence attached to a decision claim or alternative.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DecisionEvidence {
    /// Stable evidence identity or source reference.
    pub id: String,
    /// Bounded evidence statement.
    pub statement: String,
    /// Provenance state from the semantic compiler.
    pub provenance: DerivationProvenance,
}

/// One alternative evaluated by a decision kernel.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DecisionAlternative {
    /// Stable alternative identity within its decision.
    pub id: String,
    /// Human-readable alternative statement.
    pub statement: String,
    /// Hard-constraint violations discovered during evaluation.
    pub hard_constraint_violations: Vec<String>,
    /// Evidence supporting the alternative.
    pub evidence: Vec<DecisionEvidence>,
    /// Explicit consequences of selecting it.
    pub consequences: Vec<String>,
    /// Whether this alternative passed the kernel tests.
    pub kernel_tests_passed: bool,
}

/// Complete typed M4 decision kernel.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DecisionKernel {
    /// Stable decision identity.
    pub id: DecisionId,
    /// Decision lifecycle state.
    pub lifecycle: DecisionLifecycle,
    /// Optional side state.
    pub side_state: Option<DecisionSideState>,
    /// Decision question.
    pub question: String,
    /// Bounded decision scope.
    pub scope: String,
    /// Governing semantic meanings.
    pub governing_terms: Vec<TermRef>,
    /// Hard constraints that eliminate alternatives.
    pub hard_constraints: Vec<String>,
    /// Soft criteria used only after elimination.
    pub soft_criteria: Vec<String>,
    /// Measurement rules for soft criteria.
    pub measurement_rules: Vec<String>,
    /// Minimum thresholds for valid comparison.
    pub minimum_thresholds: Vec<String>,
    /// Alternatives under evaluation.
    pub alternatives: Vec<DecisionAlternative>,
    /// Decision-level evidence.
    pub evidence: Vec<DecisionEvidence>,
    /// Explicit assumptions.
    pub assumptions: Vec<String>,
    /// Explicit risks.
    pub risks: Vec<String>,
    /// Cross-system and domain consequences.
    pub consequences: Vec<String>,
    /// Reversibility statement.
    pub reversibility: String,
    /// Proof obligations governing selection.
    pub proof_obligations: Vec<String>,
    /// Validation tests that run before selection.
    pub validation_tests: Vec<String>,
    /// Selected alternative only after compilation.
    pub selected_alternative: Option<String>,
    /// Traceable selection rationale.
    pub selection_rationale: Option<String>,
}

/// Closed categories for deterministic repository observations.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RepositoryFactKind {
    /// Cargo workspace member.
    WorkspaceMember,
    /// Cargo dependency declaration.
    Dependency,
    /// Rust module or source file.
    Module,
    /// Public or private Rust symbol.
    Symbol,
    /// Rust import.
    Import,
    /// Cargo feature.
    Feature,
    /// Executable target.
    Binary,
    /// Configuration file.
    Configuration,
    /// Migration file.
    Migration,
    /// API or protocol schema.
    Schema,
    /// Test source or test function.
    Test,
    /// Ownership boundary inferred from workspace membership.
    OwnershipBoundary,
    /// Commit identity supplied by the caller.
    Commit,
    /// Diff identity supplied by the caller.
    Diff,
}

/// One source-traceable repository observation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RepositoryFact {
    /// Observation category.
    pub kind: RepositoryFactKind,
    /// Repository-relative source path, when applicable.
    pub path: Option<String>,
    /// Stable subject extracted from the source.
    pub subject: String,
    /// Bounded observation statement.
    pub statement: String,
    /// Commit identity used for extraction.
    pub commit: String,
    /// Extraction provenance is deterministic source observation.
    pub provenance: DerivationProvenance,
}

/// Deterministic Rust repository index.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RepositoryIndex {
    /// Index schema version.
    pub schema_version: u32,
    /// Repository commit from which facts were observed.
    pub commit: String,
    /// All extracted, source-traceable observations.
    pub facts: Vec<RepositoryFact>,
    /// Lowercase SHA-256 of canonical index bytes excluding this field.
    pub artifact_hash: String,
}

/// Architecture node categories observed or proposed by M5.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchitectureKind {
    /// Workspace or crate component.
    Component,
    /// Rust module.
    Module,
    /// Public interface or symbol boundary.
    Interface,
    /// Data owner.
    DataOwner,
    /// Persistence boundary.
    PersistenceBoundary,
    /// External system.
    ExternalSystem,
    /// Process.
    Process,
    /// Event.
    Event,
    /// Deployment unit.
    DeploymentUnit,
    /// Trust boundary.
    TrustBoundary,
    /// Test boundary.
    TestBoundary,
}

/// Typed architecture node with fact/proposal provenance.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ArchitectureNode {
    /// Stable graph-shaped identity.
    pub node: NodeRef,
    /// Architecture category.
    pub kind: ArchitectureKind,
    /// Human-readable name.
    pub name: String,
    /// Source path or observation reference.
    pub source: Option<String>,
    /// Observed or proposed state.
    pub provenance: DerivationProvenance,
}

/// Typed architecture relationship with explicit provenance.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ArchitectureRelationship {
    /// Source node.
    pub from: NodeRef,
    /// Target node.
    pub to: NodeRef,
    /// Closed relationship vocabulary shared with M5 design.
    pub relationship: String,
    /// Observed or proposed state.
    pub provenance: DerivationProvenance,
}

/// Deterministic architecture projection produced from repository facts.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ArchitectureSnapshot {
    /// Snapshot schema version.
    pub schema_version: u32,
    /// Commit identity of the source index.
    pub commit: String,
    /// Typed nodes.
    pub nodes: Vec<ArchitectureNode>,
    /// Provenance-bearing relationships.
    pub relationships: Vec<ArchitectureRelationship>,
    /// Lowercase SHA-256 of canonical snapshot bytes excluding this field.
    pub artifact_hash: String,
}

/// Explainable repository impact of one compiled decision change.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RepositoryChangeCone {
    /// Commit identity of the indexed repository.
    pub commit: String,
    /// Decision or change roots supplied by the caller.
    pub changed_paths: Vec<String>,
    /// Affected Rust modules.
    pub affected_modules: Vec<String>,
    /// Public symbols/interfaces in affected modules.
    pub affected_interfaces: Vec<String>,
    /// Tests likely required by the affected modules.
    pub required_tests: Vec<String>,
    /// Migrations likely implicated by the change.
    pub likely_migrations: Vec<String>,
    /// Explicitly forbidden paths that overlap the change.
    pub forbidden_paths: Vec<String>,
    /// Workspace components outside the affected cone.
    pub unaffected_components: Vec<String>,
    /// Explainable parallel-work conflicts.
    pub parallel_conflicts: Vec<String>,
}

/// Lifecycle of a bounded implementation objective.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectiveStatus {
    /// Compiled but not yet packetized.
    Ready,
    /// Superseded by a newer source state.
    Stale,
    /// Accepted for future execution, never executed by M6.
    Packetized,
}

/// Explicit reversibility classification for an objective.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reversibility {
    /// Baseline restoration is recorded and deterministic.
    Reversible,
    /// Restoration requires an explicit approval boundary.
    IrreversibleWithApproval,
}

/// Smallest complete implementation objective derived from trusted state.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BuildObjective {
    /// Immutable objective identity.
    pub objective: NodeRef,
    /// Trusted outcome governing the objective.
    pub source_outcome: NodeRef,
    /// Proof obligations that must remain satisfied.
    pub proof_obligations: Vec<NodeRef>,
    /// Compiled decisions that govern implementation.
    pub decisions: Vec<NodeRef>,
    /// Architecture nodes requiring change.
    pub architecture_change: Vec<NodeRef>,
    /// Exact dependency closure for the objective.
    pub dependency_closure: Vec<NodeRef>,
    /// Expected bounded repository delta.
    pub expected_repository_delta: Vec<String>,
    /// Observable completion evidence.
    pub completion_evidence: Vec<String>,
    /// Recorded reversibility.
    pub reversibility: Reversibility,
    /// Explicit priority and risk labels.
    pub priority: String,
    /// Bounded risk statement.
    pub risk: String,
    /// Current objective lifecycle state.
    pub status: ObjectiveStatus,
}

/// Immutable Codex implementation context compiled from one objective.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ActionPacket {
    /// Immutable packet identity.
    pub packet: NodeRef,
    /// Objective this packet implements.
    pub objective: NodeRef,
    /// Governing semantic term references.
    pub governing_terms: Vec<TermRef>,
    /// Applicable requirements and decisions.
    pub requirements: Vec<NodeRef>,
    /// Applicable compiled decisions.
    pub decisions: Vec<NodeRef>,
    /// Affected architecture nodes.
    pub affected_architecture: Vec<NodeRef>,
    /// Repository paths Codex may change.
    pub allowed_paths: Vec<String>,
    /// Repository paths Codex must not change.
    pub forbidden_paths: Vec<String>,
    /// Required interfaces and invariants.
    pub required_interfaces: Vec<String>,
    /// Invariants that must remain true.
    pub invariants: Vec<String>,
    /// Explicit non-goals.
    pub non_goals: Vec<String>,
    /// Deterministic commands and acceptance tests.
    pub required_commands: Vec<String>,
    /// Independent acceptance tests for the objective.
    pub acceptance_tests: Vec<String>,
    /// Known non-blocking holes preserved for review.
    pub known_holes: Vec<String>,
    /// Finite execution bound; M6 does not execute it.
    pub execution_budget: String,
    /// Baseline restoration policy.
    pub reversibility: Reversibility,
    /// Source artifact hash binding this packet.
    pub source_artifact_hash: String,
}

/// Lifecycle of one isolated action-packet execution.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionStatus {
    /// Packet is ready for an isolated run.
    Prepared,
    /// Codex or the bounded executor is running.
    Running,
    /// A candidate commit was produced.
    CandidateProduced,
    /// Independent validators are evaluating the candidate.
    Validating,
    /// All applicable validators accepted the candidate.
    Accepted,
    /// Candidate failed validation.
    Rejected,
    /// A bounded repair objective is required.
    RepairRequired,
    /// Domain input is required before continuation.
    DomainInputRequired,
    /// Architecture authorization is required.
    ArchitectureDecisionRequired,
    /// Security approval is required.
    SecurityApprovalRequired,
}

/// Defect class recorded before any repair or retry.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureClass {
    /// Semantic term or hole compilation defect.
    SemanticCompilation,
    /// Dependency or stale-cone defect.
    DependencyClosure,
    /// Compiled decision defect.
    Decision,
    /// Architecture consequence defect.
    Architecture,
    /// Action-packet contract defect.
    ActionPacket,
    /// Candidate implementation defect.
    CodexImplementation,
    /// Independent validator defect.
    Validator,
}

/// One independent validator outcome for an execution candidate.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ValidationResult {
    /// Stable validator identity.
    pub validator: String,
    /// Obligation or contract checked.
    pub obligation: String,
    /// Whether the check passed.
    pub passed: bool,
    /// Deterministic evidence or failure output.
    pub evidence: String,
}

/// Immutable account of one isolated action-packet run.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ExecutionRecord {
    /// Stable execution identity.
    pub execution: NodeRef,
    /// Packet executed.
    pub packet: NodeRef,
    /// Known baseline commit.
    pub baseline_commit: String,
    /// Isolated Git worktree path.
    pub worktree: String,
    /// Recorded executor configuration.
    pub configuration: String,
    /// Bounded allowed paths copied from the packet.
    pub allowed_paths: Vec<String>,
    /// Captured commands and results.
    pub commands: Vec<String>,
    /// Candidate commit, if one was produced.
    pub candidate_commit: Option<String>,
    /// Deterministic validation outcomes.
    pub validations: Vec<ValidationResult>,
    /// Explicit lifecycle state.
    pub status: ExecutionStatus,
    /// Failure classification, when rejected or escalated.
    pub failure_class: Option<FailureClass>,
}

/// Authoritative reason that forbids another loop iteration.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LoopStopReason {
    /// A blocking semantic hole remains.
    SemanticHole,
    /// Requirements or locked meanings conflict.
    Conflict,
    /// An irreversible decision lacks approval.
    UnauthorizedIrreversibleDecision,
    /// A trust or security boundary changed.
    SecurityChange,
    /// Validation failed repeatedly.
    RepeatedValidationFailure,
    /// The loop budget is exhausted.
    BudgetExhausted,
    /// The authoritative goal is complete.
    GoalComplete,
    /// Authoritative state is inconsistent.
    InconsistentState,
    /// The next objective exceeds the active milestone.
    ScopeOverflow,
    /// No ready objective exists.
    NoReadyObjective,
}

/// Authoritative state loaded for one persistent-loop iteration.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BuildLoopState {
    /// Long-horizon goal identity.
    pub horizon: NodeRef,
    /// Active milestone identity.
    pub active_milestone: String,
    /// Candidate objectives available to the loop.
    pub objectives: Vec<BuildObjective>,
    /// Prior execution evidence.
    pub executions: Vec<ExecutionRecord>,
    /// Persisted stop reason, if iteration is forbidden.
    pub stop_reason: Option<LoopStopReason>,
}

/// Result of deterministic loop selection.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum LoopDecision {
    /// Compile and execute this exact ready objective.
    Continue { objective: NodeRef },
    /// Stop before selecting another objective.
    Stop { reason: LoopStopReason },
}

/// Lifecycle state of one interruption-safe compiler continuation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContinuationStatus {
    /// The record may be resumed only against its exact authoritative pre-state.
    Pending,
    /// The record was resumed and cannot select or apply work again.
    Consumed,
}

/// Git-backed state required to resume one interrupted compiler cycle safely.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ContinuationRecord {
    /// Stable identity of this one cycle record.
    pub cycle_id: String,
    /// Hash of the authoritative loop state before selection.
    pub pre_state_hash: String,
    /// Exact selection result retained before interruption.
    pub decision: LoopDecision,
    /// Whether the retained selection remains available for one resume.
    pub status: ContinuationStatus,
}

/// One immutable historical artifact in the self-hosting corpus.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CorpusEntry {
    /// Stable artifact identity.
    pub artifact: NodeRef,
    /// Git-backed source path or release reference.
    pub source: String,
    /// Expected lowercase SHA-256 digest.
    pub sha256: String,
}

/// Frozen historical corpus used for differential self-hosting validation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct FrozenCorpusManifest {
    /// Manifest schema version.
    pub schema_version: u32,
    /// Trusted compiler release that owns the corpus.
    pub trusted_compiler: String,
    /// Semantic, graph, decision, packet, and validator artifacts.
    pub entries: Vec<CorpusEntry>,
    /// Lowercase SHA-256 of canonical entries excluding this field.
    pub manifest_hash: String,
}

/// Classified difference between trusted and candidate compiler output.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DifferentialDifference {
    /// Artifact being compared.
    pub artifact: NodeRef,
    /// Trusted digest.
    pub trusted_sha256: String,
    /// Candidate digest.
    pub candidate_sha256: String,
    /// Human-reviewable classification.
    pub classification: String,
}

/// Deterministic differential compilation report.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DifferentialReport {
    /// Trusted compiler release.
    pub trusted_compiler: String,
    /// Candidate compiler release or commit.
    pub candidate_compiler: String,
    /// All classified output differences.
    pub differences: Vec<DifferentialDifference>,
    /// Whether the candidate may proceed to human review.
    pub eligible_for_review: bool,
}

/// Version-independent validator artifact consumed by the trusted compiler
/// bridge before a candidate may enter human promotion review.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct TrustedValidatorArtifact {
    /// Stable bridge schema version independent of compiler package versions.
    pub schema_version: u32,
    /// Trusted compiler identity that owns the frozen expectations.
    pub trusted_compiler: String,
    /// Candidate compiler identity being evaluated.
    pub candidate_compiler: String,
    /// Canonical frozen-corpus manifest digest.
    pub corpus_manifest_hash: String,
    /// Classified differences from the trusted comparison.
    pub differences: Vec<DifferentialDifference>,
    /// Whether the trusted bridge permits human review.
    pub eligible_for_review: bool,
    /// SHA-256 binding of all fields except this field.
    pub artifact_hash: String,
}

/// Human-controlled disposition for a candidate compiler promotion.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum PromotionDisposition {
    /// Candidate is reviewable but has not been authorized.
    ReviewRequired,
    /// Human approval authorizes promotion after all gates pass.
    HumanApproved,
    /// Candidate is explicitly rejected and cannot be promoted.
    Rejected,
}

/// Evidence-bound review state for promoting a candidate compiler.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SelfHostingReview {
    /// Trusted compiler release that performs validation.
    pub trusted_compiler: String,
    /// Candidate compiler release or commit under review.
    pub candidate_compiler: String,
    /// Canonical frozen-corpus manifest digest.
    pub corpus_manifest_hash: String,
    /// Differential output produced by the trusted compiler.
    pub differential: DifferentialReport,
    /// Protected subsystems touched by the candidate.
    pub protected_subsystems: Vec<String>,
    /// Human approval evidence, required when protected subsystems change.
    pub approval_evidence: Option<String>,
    /// Known rollback commit or release reference.
    pub rollback_reference: String,
    /// Promotion remains explicit state rather than an implicit side effect.
    pub disposition: PromotionDisposition,
}

/// Lifecycle state of a human-authorized compiler promotion record.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum PromotionStatus {
    /// Evidence is compiled but release has not been applied.
    Prepared,
    /// The approved candidate release was applied.
    Promoted,
    /// The candidate was reverted through the recorded rollback reference.
    RolledBack,
}

/// Immutable evidence record for a candidate compiler release.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SelfHostingPromotion {
    /// Review that supplied differential and human-approval evidence.
    pub review: SelfHostingReview,
    /// Candidate Git commit selected for release.
    pub candidate_commit: String,
    /// Signed release tag selected for release.
    pub release_tag: String,
    /// Hash of the version-independent validator artifact accepted by the bridge.
    pub validator_artifact_hash: String,
    /// Current promotion lifecycle state.
    pub status: PromotionStatus,
}

/// Complete deterministic output of one M2 goal interaction.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GoalInteractionArtifact {
    /// Goal-interaction artifact schema version.
    pub schema_version: u32,
    /// Compiler version included in artifact identity.
    pub compiler_version: String,
    /// Canonical goal source written by the lifecycle server.
    pub goal_source: GoalSource,
    /// Existing M0 semantic compilation for this goal.
    pub goal_compilation: GoalCompilation,
    /// Candidate dispositions.
    pub candidate_resolutions: Vec<CandidateResolution>,
    /// Candidate proof obligations.
    pub proof_obligations: Vec<DerivedGoalRecord>,
    /// Candidate evidence requirements.
    pub evidence_requirements: Vec<DerivedGoalRecord>,
    /// Candidate failure states.
    pub failure_states: Vec<DerivedGoalRecord>,
    /// Candidate counterexamples.
    pub counterexamples: Vec<DerivedGoalRecord>,
    /// Preserved assumptions.
    pub assumptions: Vec<String>,
    /// Goal and exact term nodes affected by this compilation.
    pub affected_nodes: Vec<NodeRef>,
    /// Focused unresolved questions.
    pub blocking_questions: Vec<BlockingQuestion>,
    /// Lowercase SHA-256 of canonical payload excluding this field.
    pub artifact_hash: String,
}

/// Sorted semantic source state supplied to compiler passes.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectSource {
    /// Versioned semantic term registry.
    pub terms: Vec<SemanticTerm>,
    /// Versioned desired outcomes.
    pub goals: Vec<GoalSource>,
}

/// Deterministic, read-only projection of Git-backed compiler state for M10.
///
/// Optional graph state is retained as `None` when no graph source exists;
/// absence is therefore visible rather than fabricated. Goal compilations
/// preserve provisional semantic closure and readiness exactly as compiled.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkbenchProjection {
    /// Projection schema version independent of presentation clients.
    pub schema_version: u32,
    /// Compiler version used to form this projection.
    pub compiler_version: String,
    /// Explicitly selected active milestone.
    pub active_milestone: String,
    /// Authoritative semantic and goal source records.
    pub source: ProjectSource,
    /// Deterministic goal compilations derived from the source.
    pub goal_compilations: Vec<GoalCompilation>,
    /// Authoritative graph state, when the repository contains graph records.
    pub graph: Option<GraphState>,
    /// Authoritative persistent-loop state, when initialized.
    pub loop_state: Option<BuildLoopState>,
    /// Canonical evidence for authority-gated workbench applications.
    pub application_evidence: Vec<WorkbenchApplicationEvidence>,
    /// Retained typed proposal evaluation results, including rejections.
    pub operation_results: Vec<WorkbenchOperationResult>,
    /// Lowercase SHA-256 of the canonical projection payload excluding hash.
    pub artifact_hash: String,
}

/// Typed transition proposed against one compiler-owned record.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum WorkbenchMutation {
    /// Request activation of a named milestone; application remains a later
    /// authority-gated operation.
    SetActiveMilestone { milestone: String },
    /// Request a lifecycle transition for one objective.
    SetObjectiveStatus { status: ObjectiveStatus },
}

/// Source-artifact-bound mutation proposal submitted to the M10 operation
/// validator. It is a proposal only and never performs a write by itself.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkbenchMutationProposal {
    /// Proposal schema version.
    pub schema_version: u32,
    /// Stable operation identity.
    pub operation: NodeRef,
    /// Exact compiler-owned target record.
    pub target: NodeRef,
    /// Typed transition requested for the target.
    pub mutation: WorkbenchMutation,
    /// Canonical source artifact hash from which the proposal was formed.
    pub source_artifact_hash: String,
    /// Human-readable reason retained as proposal evidence.
    pub rationale: String,
}

/// Deterministic disposition of a workbench mutation proposal.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkbenchOperationDisposition {
    /// Proposal satisfies the pure contract and may enter a later authority
    /// gate; no authoritative write has occurred.
    Accepted,
    /// Proposal failed a deterministic contract check.
    Rejected,
}

/// Evidence returned by pure M10 mutation validation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkbenchOperationResult {
    /// The exact proposal evaluated.
    pub proposal: WorkbenchMutationProposal,
    /// Deterministic accepted/rejected disposition.
    pub disposition: WorkbenchOperationDisposition,
    /// Stable rejection reason, absent only for accepted proposals.
    pub reason: Option<String>,
}

/// Canonical evidence for an authority-gated operation application attempt.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WorkbenchApplicationEvidence {
    /// Typed proposal disposition and stable rejection reason, if any.
    pub result: WorkbenchOperationResult,
    /// Canonical hash of the authoritative pre-state.
    pub pre_state_hash: String,
    /// Canonical hash of the applied post-state, absent when rejected.
    pub post_state_hash: Option<String>,
    /// Compiler-selected authoritative path whose bytes may change.
    pub authoritative_path: String,
}

/// Stable graph-node identity.
///
/// Node IDs use the same registered hierarchical grammar as semantic terms and
/// goals, but remain a distinct type so graph APIs cannot accept the wrong ID
/// category accidentally.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NodeId(String);

impl NodeId {
    /// Validates and constructs a graph-node identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_hierarchical_id("node", &value)?;
        Ok(Self(value))
    }

    /// Returns the canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for NodeId {
    type Err = IdentifierError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for NodeId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for NodeId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Stable graph-edge identity, distinct from the nodes it connects.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EdgeId(String);

impl EdgeId {
    /// Validates and constructs a graph-edge identifier.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        validate_hierarchical_id("edge", &value)?;
        Ok(Self(value))
    }

    /// Returns the canonical identifier text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for EdgeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl FromStr for EdgeId {
    type Err = IdentifierError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::new(value)
    }
}

impl Serialize for EdgeId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EdgeId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Exact identity of one graph-node version.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
pub struct NodeRef {
    /// Stable graph-node ID.
    pub id: NodeId,
    /// Positive node version.
    pub version: TermVersion,
}

impl fmt::Display for NodeRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}@{}", self.id, self.version)
    }
}

/// Closed set of node categories authorized by the initial architecture.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeKind {
    /// Registered semantic meaning.
    SemanticTerm,
    /// Desired outcome source.
    Goal,
    /// Evidence-bearing observation.
    Observation,
    /// Observable trusted result.
    Outcome,
    /// Condition whose evidence would prove an outcome or requirement.
    ProofObligation,
    /// Bounded system requirement.
    Requirement,
    /// Recorded implementation-bearing choice.
    Decision,
    /// Explicit alternative to a decision.
    DecisionAlternative,
    /// Replaceable structural subsystem.
    ArchitectureComponent,
    /// Typed subsystem boundary.
    Interface,
    /// Property that valid state must preserve.
    Invariant,
    /// Deterministic or empirical check.
    Evaluation,
    /// Bounded objective supplied to an implementation agent.
    BuildObjective,
    /// Portable action input for an executor.
    ActionPacket,
    /// One recorded execution.
    Execution,
    /// Evidence produced by a runtime execution.
    RuntimeEvidence,
}

/// Closed relationship vocabulary from the authoritative node-edge model.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Relationship {
    /// One node controls the meaning or validity of another.
    Governs,
    /// One node declares another necessary.
    Requires,
    /// One node makes another possible.
    Enables,
    /// One node bounds another.
    Constrains,
    /// Nodes record an explicit conflict.
    ConflictsWith,
    /// One node supplies support for another.
    Supports,
    /// One node records contradiction with another.
    Contradicts,
    /// One node tests another.
    Tests,
    /// One node implements another.
    Implements,
    /// One node realizes another.
    Realizes,
    /// One node explicitly invalidates another.
    Invalidates,
    /// One node replaces an earlier node without erasing it.
    Supersedes,
    /// One node produces another.
    Produces,
}

/// Lifecycle state relevant to M1 graph compilation.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeStatus {
    /// Node is eligible for compilation when the graph is otherwise valid.
    Current,
    /// Upstream change means the node must be revalidated before compilation.
    Stale,
}

/// Explicit selection of whether and how change traverses an edge.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum InvalidationDirection {
    /// Change at `from` propagates to `to`.
    FromTo,
    /// Change at `to` propagates to `from`.
    ToFrom,
    /// This relationship is queryable but does not propagate staleness.
    None,
}

/// Canonical repository-relative source path.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceRef(String);

impl SourceRef {
    /// Constructs a non-empty normalized path that cannot escape its repository.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        let valid = !value.is_empty()
            && !value.starts_with('/')
            && !value.contains('\\')
            && value
                .split('/')
                .all(|segment| !segment.is_empty() && segment != "." && segment != "..");
        if !valid {
            return Err(IdentifierError::InvalidFormat {
                kind: "source path",
                value,
            });
        }
        Ok(Self(value))
    }

    /// Returns the canonical repository-relative path text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceRef {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Serialize for SourceRef {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SourceRef {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// Lowercase SHA-256 binding a node to canonical source bytes.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceHash(String);

impl SourceHash {
    /// Constructs a source hash only from its canonical 64-character form.
    pub fn new(value: impl Into<String>) -> Result<Self, IdentifierError> {
        let value = value.into();
        let valid = value.len() == 64
            && value
                .chars()
                .all(|character| character.is_ascii_digit() || ('a'..='f').contains(&character));
        if !valid {
            return Err(IdentifierError::InvalidFormat {
                kind: "source hash",
                value,
            });
        }
        Ok(Self(value))
    }

    /// Returns the lowercase hexadecimal digest.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceHash {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Serialize for SourceHash {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for SourceHash {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

/// One typed and provenance-bound graph node.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct GraphNode {
    /// Stable node ID.
    pub id: NodeId,
    /// Positive node version.
    pub version: TermVersion,
    /// Closed node category.
    pub kind: NodeKind,
    /// Current or invalidated lifecycle state.
    pub status: NodeStatus,
    /// Repository-relative authoritative source.
    pub source: SourceRef,
    /// Hash of canonical source bytes.
    pub source_hash: SourceHash,
    /// Human-readable node name.
    pub title: String,
    /// Bounded human-readable assertion represented by the node.
    pub statement: String,
}

impl GraphNode {
    /// Returns the node's exact identity.
    #[must_use]
    pub fn reference(&self) -> NodeRef {
        NodeRef {
            id: self.id.clone(),
            version: self.version,
        }
    }
}

/// One explicit, addressable relationship and its propagation rule.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct GraphEdge {
    /// Stable edge identity.
    pub id: EdgeId,
    /// Semantic relationship label.
    pub relationship: Relationship,
    /// Authored from endpoint.
    pub from: NodeRef,
    /// Authored to endpoint.
    pub to: NodeRef,
    /// Explicit invalidation propagation direction.
    pub invalidation: InvalidationDirection,
    /// Repository-relative edge source.
    pub source: SourceRef,
    /// Human-readable reason this relationship exists.
    pub rationale: String,
}

impl GraphEdge {
    /// Returns the exact upstream-to-dependent arc selected for invalidation.
    #[must_use]
    pub fn propagation_arc(&self) -> Option<(&NodeRef, &NodeRef)> {
        match self.invalidation {
            InvalidationDirection::FromTo => Some((&self.from, &self.to)),
            InvalidationDirection::ToFrom => Some((&self.to, &self.from)),
            InvalidationDirection::None => None,
        }
    }
}

/// Canonically sortable file-authoritative graph state.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct GraphState {
    /// Exact typed graph nodes.
    pub nodes: Vec<GraphNode>,
    /// Explicit typed graph edges.
    pub edges: Vec<GraphEdge>,
}

/// Classification that determines whether a question is evidence-solvable or
/// must remain a human-authority gate.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum ResolutionQuestionClass {
    /// A claim that can be checked against authoritative evidence.
    Factual,
    /// A claim testable through documentation, experiments, or prototypes.
    Technical,
    /// A claim derivable from the repository or compiled dependency graph.
    RepositoryDerived,
    /// A claim whose answer depends on upstream compiled state.
    DependencyDerived,
    /// A provider or capability comparison question.
    ToolSelection,
    /// A question about bounded cost, value, or resource trade-offs.
    Economic,
    /// A forecast that must retain uncertainty and later validation.
    Predictive,
    /// A policy, preference, authorization, value, or irreversible-risk question.
    HumanAuthority,
}

/// Authority required before a resolution may govern a consequential action.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum ResolutionAuthority {
    /// Evidence and deterministic checks are sufficient for a recommendation.
    Evidence,
    /// A permitted human must decide or explicitly authorize.
    Human,
}

/// Explicit action requested from the human after resolution work is complete.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum ResolutionHumanAction {
    /// Accept the recommended resolution without changing it.
    Confirm,
    /// Reject the recommendation.
    Reject,
    /// Choose one of the compiled alternatives.
    SelectAlternative,
    /// Supply evidence unavailable to the planner.
    SupplyEvidence,
    /// Grant authority for a consequential or irreversible step.
    Authorize,
    /// Defer the decision while preserving the packet and uncertainty.
    Defer,
}

/// Discourse function carried by an intent source.
///
/// This is intentionally distinct from the truth of the sentence: a caveat
/// can constrain a request, and a correction can supersede an earlier scope,
/// without becoming an implementation decision by itself.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum IntentSpeechAct {
    /// Requests a capability or change.
    Request,
    /// Corrects or refines previously compiled intent.
    Correction,
    /// Bounds a claim or request without asking for a new capability.
    Caveat,
    /// Proposes a claim that requires testing or evidence.
    Hypothesis,
    /// Explicitly changes the applicable scope.
    ScopeBoundary,
    /// Asks for an answer or resolution.
    Question,
}

/// Epistemic role of the framed language.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum IntentEpistemicStatus {
    /// A requested outcome or operation.
    Requested,
    /// A limitation on what may be claimed.
    Caveated,
    /// A proposed explanation or design claim.
    Hypothetical,
    /// A meaning that is not resolved yet.
    Unresolved,
    /// A claim supported by recorded evidence.
    EvidenceBacked,
}

/// Scope effect of the current intent frame on already compiled context.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum IntentScopeChange {
    /// The frame does not alter scope.
    None,
    /// The frame narrows the active scope.
    Narrow,
    /// The frame broadens the active scope.
    Broaden,
    /// The frame supersedes a prior scope or interpretation.
    Supersede,
}

/// Expected compiler output implied by the framed intent.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum IntentExpectedOutput {
    /// A bounded implementation plus deterministic proof.
    ImplementationAndProof,
    /// An evidence-acquisition or experiment plan.
    EvidencePlan,
    /// A compiled decision or recommendation.
    Decision,
    /// A reviewable explanation without mutation.
    Explanation,
    /// A human confirmation packet.
    Confirmation,
}

/// Proof obligation attached to a framed intent.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum IntentProofRequirement {
    /// Deterministic implementation evidence is required before acceptance.
    Deterministic,
    /// Reality-facing evidence must be acquired before the claim is accepted.
    Empirical,
    /// The frame is contextual only and does not authorize implementation.
    None,
}

/// Stable provenance for the source item from which an intent frame was
/// compiled. Both fields are retained rather than inferred from transcript
/// position so restart cannot silently change the frame's source.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct IntentSourceReference {
    /// Stable identity of the retained transcript, prompt, or context source.
    pub source_id: String,
    /// Stable location within that source, such as a turn or context-item ID.
    pub context_id: String,
}

/// Explicit relationship from an intent frame to prior intent state.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum IntentLineage {
    /// The frame begins a lineage and does not refer to a prior frame.
    Root,
    /// The frame replies to prior context without replacing its applicability.
    RespondsTo {
        /// Addressable prior frame receiving the response.
        prior_frame: IntentFrameId,
    },
    /// The frame replaces prior applicability and names the exact graph root
    /// whose declared dependency cone must be invalidated.
    Supersedes {
        /// Addressable prior frame whose applicable meaning is replaced.
        prior_frame: IntentFrameId,
        /// Exact compiled node that anchors deterministic invalidation.
        invalidation_root: NodeRef,
    },
}

/// Context-bearing interpretation of one intent-source utterance.
///
/// The frame preserves discourse function and epistemic limits so a caveat or
/// correction cannot accidentally replace the requested engineering outcome.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct IntentFrame {
    /// Stable frame identity used by explicit lineage references.
    pub id: IntentFrameId,
    /// Addressable retained source from which the frame was compiled.
    pub source: IntentSourceReference,
    /// Explicit relation to prior intent state, if any.
    pub lineage: IntentLineage,
    /// Original language retained as residue/provenance.
    pub source_text: String,
    /// Discourse function of the source language.
    pub speech_act: IntentSpeechAct,
    /// Capability or outcome the compiler is expected to address.
    pub target_capability: String,
    /// Epistemic role of the source language.
    pub epistemic_status: IntentEpistemicStatus,
    /// How this frame changes existing scope.
    pub scope_change: IntentScopeChange,
    /// Form of output the compiler must produce.
    pub expected_output: IntentExpectedOutput,
    /// Proof mode required before the output can be accepted.
    pub proof_requirement: IntentProofRequirement,
    /// Explicit obligations that make the requested output testable.
    pub proof_obligations: Vec<String>,
}

/// Hard limits for evidence acquisition and reasoning spend.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ResolutionBudget {
    /// Maximum model tokens allocated to this packet.
    pub max_tokens: u64,
    /// Maximum wall-clock seconds allocated to this packet.
    pub max_wall_clock_seconds: u64,
    /// Maximum external capability/tool calls.
    pub max_tool_calls: u32,
    /// Maximum permitted external spend in minor currency units.
    pub max_external_cost_minor: u64,
}

/// A bounded resource dimension that stopped one resolution packet.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionBudgetDimension {
    /// The packet exhausted its permitted model-token allocation.
    Tokens,
    /// The packet exhausted its permitted wall-clock allocation.
    WallClock,
    /// The packet exhausted its permitted tool-call allocation.
    ToolCalls,
    /// The packet exhausted its permitted external-cost allocation.
    ExternalCost,
}

/// Terminal state of a bounded ResolutionPacket.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionDisposition {
    /// A recommendation remained within budget and passed validation.
    Recommended,
    /// A resource bound was reached and no recommendation may control action.
    BudgetStopped,
    /// Evidence or authority is insufficient and a named next input is required.
    Escalated,
}

/// Reviewable result of compiler-led question resolution.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ResolutionPacket {
    /// Stable question identity.
    pub question: QuestionId,
    /// Why resolving this question matters.
    pub why_it_matters: String,
    /// Dependency nodes affected by the answer.
    pub affected_dependency_cone: Vec<NodeRef>,
    /// Exact authoritative graph node from which the dependency cone is derived.
    pub dependency_root: NodeRef,
    /// How the question should be solved.
    pub question_class: ResolutionQuestionClass,
    /// Authority required before the answer can govern action.
    pub required_authority: ResolutionAuthority,
    /// Evidence the planner sought.
    pub evidence_sought: Vec<String>,
    /// Evidence actually obtained, retaining provenance text or references.
    pub evidence_obtained: Vec<String>,
    /// Candidate answers, ordered canonically by the compiler.
    pub candidate_resolutions: Vec<String>,
    /// Counterexamples tested against the candidates.
    pub counterexamples: Vec<String>,
    /// Consequences traced from the recommendation.
    pub consequences: Vec<String>,
    /// Uncertainty that remains after bounded resolution.
    pub unresolved_uncertainty: Vec<String>,
    /// Compute and external limits used by the planner.
    pub budget: ResolutionBudget,
    /// Compute actually consumed.
    pub compute_consumed: ResolutionBudget,
    /// Recommended candidate, if one survived validation.
    pub recommended_resolution: Option<String>,
    /// Explicit terminal outcome after bounded resolution.
    pub disposition: ResolutionDisposition,
    /// Every canonical budget dimension that stopped the packet.
    pub stopped_dimensions: Vec<ResolutionBudgetDimension>,
    /// Required next evidence or authority when the packet escalates.
    pub escalation_requirement: Option<String>,
    /// The next human-authority operation.
    pub requested_human_action: ResolutionHumanAction,
}

fn validate_hierarchical_id(kind: &'static str, value: &str) -> Result<(), IdentifierError> {
    if value.is_empty() {
        return Err(IdentifierError::Empty);
    }
    let segments: Vec<_> = value.split('.').collect();
    let valid = segments.len() >= 2
        && segments.iter().all(|segment| {
            let mut chars = segment.chars();
            chars.next().is_some_and(is_lower_alphanumeric)
                && chars.all(|character| is_lower_alphanumeric(character) || character == '-')
        });
    if !valid {
        return Err(IdentifierError::InvalidFormat {
            kind,
            value: value.to_owned(),
        });
    }
    Ok(())
}

fn is_lower_alphanumeric(character: char) -> bool {
    character.is_ascii_lowercase() || character.is_ascii_digit()
}

#[cfg(test)]
mod tests {
    use super::{GoalId, NodeId, PassId, SourceHash, SourceRef, TermId, TermVersion};

    #[test]
    fn typed_identifiers_reject_unregistered_forms() {
        assert!(TermId::new("language.semantic-term").is_ok());
        assert!(GoalId::new("blueprint.goal.m0").is_ok());
        assert!(TermId::new("Semantic Term").is_err());
        assert!(GoalId::new("goal").is_err());
        assert!(PassId::new("resolve-governing-terms").is_ok());
        assert!(PassId::new("Resolve Terms").is_err());
    }

    #[test]
    fn version_zero_is_not_domain_state() {
        assert!(TermVersion::new(0).is_err());
        assert_eq!(TermVersion::new(1).map(TermVersion::get), Ok(1));
    }

    #[test]
    fn graph_ids_paths_and_hashes_reject_unregistered_forms() {
        assert!(NodeId::new("blueprint.outcome.m1").is_ok());
        assert!(NodeId::new("Outcome M1").is_err());
        assert!(SourceRef::new(".blueprint/graph/nodes/outcome.md").is_ok());
        assert!(SourceRef::new("../outside.md").is_err());
        assert!(SourceRef::new("/absolute.md").is_err());
        assert!(SourceHash::new("a".repeat(64)).is_ok());
        assert!(SourceHash::new("A".repeat(64)).is_err());
    }
}
