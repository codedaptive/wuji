use crate::{JoinError, Oid};

pub fn onto_found(found: Option<Oid>, onto: &Oid) -> Result<(), JoinError> {
    match found {
        Some(_) => Ok(()),
        None => Err(JoinError::OntoMissing(onto.clone())),
    }
}
