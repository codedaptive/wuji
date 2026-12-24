use crate::{JoinError, Oid};

pub fn tip_found(found: Option<Oid>, tip: &str) -> Result<Oid, JoinError> {
    found.ok_or_else(|| JoinError::TipMissing(tip.to_string()))
}
