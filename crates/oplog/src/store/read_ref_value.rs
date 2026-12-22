use wuji_types::{Oid};

use super::OplogError;

pub fn read_ref_value<G: ?Sized + wuji_api::GitRefs>(git: &G, refname: &str) -> Result<Option<Oid>, OplogError> {
    git.read_ref(refname).map_err(OplogError::Git)
}
