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
}

/// Strength of semantic-closure conclusion permitted by current evidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticClosureClaim {
    /// No unresolved meaning was found only within phrases the compiler knew
    /// to inspect; complete semantic closure is not claimed.
    Provisional,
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

/// Sorted semantic source state supplied to compiler passes.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProjectSource {
    /// Versioned semantic term registry.
    pub terms: Vec<SemanticTerm>,
    /// Versioned desired outcomes.
    pub goals: Vec<GoalSource>,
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
    use super::{GoalId, PassId, TermId, TermVersion};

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
}
