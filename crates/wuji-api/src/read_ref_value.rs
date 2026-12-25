use crate::GitRefs;
use wuji_types::{Oid, OplogError};

pub fn read_ref_value<G: ?Sized + GitRefs>(git: &G, refname: &str) -> Result<Option<Oid>, OplogError> {
    git.read_ref(refname).map_err(OplogError::Git)
}
