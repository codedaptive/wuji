use crate::squash::SquashError;
use wuji_api::GitRefs;
use wuji_types::Oid;

pub(crate) fn check_attr_source<G: ?Sized + GitRefs>(git: &G, commit: &Oid) -> Result<(), SquashError> {
    match git.rev_parse(commit.as_str()).map_err(SquashError::Git)? {
        Some(_) => Ok(()),
        None => Err(SquashError::AttrSourceMissing { commit: commit.clone() }),
    }
}
