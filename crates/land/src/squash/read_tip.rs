use crate::squash::SquashError;
use wuji_api::GitRefs;
use wuji_types::Oid;

pub(crate) fn read_tip<G: ?Sized + GitRefs>(git: &G, refname: &str) -> Result<Oid, SquashError> {
    git.read_ref(refname)
        .map_err(SquashError::Git)?
        .ok_or_else(|| SquashError::RefMissing { refname: refname.to_string() })
}
