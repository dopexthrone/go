use blueprint_domain::{
    GoalId, GoalProposal, GoalSource, GoalStatus, NodeRef, ProjectSource, SemanticCandidate,
    SemanticTerm, TermId, TermRef, TermStatus, TermVersion,
};
use blueprint_engine::{
    canonical_outcome_proof_bytes, compile_goal_proposal, compile_outcome_proof_contract,
};
use blueprint_source::{read_outcome_proof_contract, write_outcome_proof_contract};

#[test]
fn chair_occupancy_contract_persists_complete_candidate_and_accepted_corpus()
-> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let term_ref = TermRef {
        id: TermId::new("language.occupancy")?,
        version: TermVersion::new(1)?,
    };
    let project = ProjectSource {
        terms: vec![SemanticTerm {
            id: term_ref.id.clone(),
            version: term_ref.version,
            status: TermStatus::Locked,
            scope: vec!["studio-operations".to_owned()],
            title: "Occupancy".to_owned(),
            definition: "A recorded chair usage state.".to_owned(),
            exclusions: vec!["Guessed occupancy.".to_owned()],
            implications: vec!["Evidence is retained.".to_owned()],
            examples: Vec::new(),
            counterexamples: Vec::new(),
        }],
        goals: vec![GoalSource {
            id: GoalId::new("blueprint.goal.placeholder")?,
            version: TermVersion::new(1)?,
            status: GoalStatus::Draft,
            title: "Placeholder".to_owned(),
            outcome: "A placeholder exists.".to_owned(),
            governing_terms: vec![term_ref.clone()],
            decision_phrases: Vec::new(),
        }],
    };
    let artifact = compile_goal_proposal(
        project,
        GoalProposal {
            id: GoalId::new("blueprint.goal.chair-occupancy")?,
            version: TermVersion::new(1)?,
            title: "Chair occupancy".to_owned(),
            outcome: "A remote studio owner can trust daily chair occupancy.".to_owned(),
            candidates: vec![SemanticCandidate {
                phrase: "daily chair occupancy".to_owned(),
                blocking: true,
                term: Some(term_ref),
            }],
            proof_obligations: vec!["Occupancy evidence is reproducible.".to_owned()],
            evidence_requirements: vec!["A daily occupancy record exists.".to_owned()],
            failure_states: vec!["Occupancy cannot be trusted.".to_owned()],
            counterexamples: vec!["A guessed count is accepted.".to_owned()],
            assumptions: vec!["Check-ins are retained.".to_owned()],
        },
        "0.4.0",
    )?;
    let contract = compile_outcome_proof_contract(&artifact)?;
    let canonical = canonical_outcome_proof_bytes(&contract)?;
    assert_eq!(canonical, canonical_outcome_proof_bytes(&contract)?);
    let bytes = serde_json::to_vec(&contract)?;
    let path = write_outcome_proof_contract(root.path(), &contract, &bytes)?;
    assert!(path.is_file());
    let loaded = read_outcome_proof_contract(root.path(), &contract.goal)?;
    assert_eq!(loaded, contract);
    assert!(
        loaded.records.iter().any(|record| {
            record.provenance == blueprint_domain::DerivationProvenance::Accepted
        })
    );
    assert!(loaded.records.iter().any(|record| {
        record.statement == "duplicate source events cannot duplicate occupancy"
    }));
    assert_eq!(loaded.relationships.len(), loaded.records.len() - 1);
    let _goal_ref: NodeRef = loaded.goal;
    Ok(())
}
