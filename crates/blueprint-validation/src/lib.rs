//! Deterministic schema and accepted-baseline validation for M0.

use blueprint_domain::{GoalSource, SemanticTerm, TermId, TermRef, TermStatus, TermVersion};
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
    use super::{ValidationError, validate_locked_terms, validate_registry};
    use blueprint_domain::{SemanticTerm, TermId, TermStatus, TermVersion};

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
}
