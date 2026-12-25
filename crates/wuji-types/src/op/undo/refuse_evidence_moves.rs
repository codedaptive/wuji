use crate::{OplogError, RefMove, EVIDENCE_PREFIX};

pub fn refuse_evidence_moves(moves: &[RefMove]) -> Result<(), OplogError> {
    match moves.iter().find(|m| m.refname.starts_with(EVIDENCE_PREFIX)) {
        Some(m) => Err(OplogError::EvidenceRecord {
            refname: m.refname.clone(),
        }),
        None => Ok(()),
    }
}
