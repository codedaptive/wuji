use wuji_api::GitRefs;
use crate::JoinError;
use wuji_types::Oid;

pub(crate) fn check_onto<G: ?Sized + GitRefs>(git: &G, onto: &Oid) -> Result<(), JoinError> {
    match git.rev_parse(onto.as_str())? {
        Some(_) => Ok(()),
        None => Err(JoinError::OntoMissing(onto.clone())),
    }
}
