use wuji_api::GitRefs;
use wuji_types::{check_ref_names, name_moves, OplogError};

pub(crate) fn check_restore_ref_names<G: ?Sized + GitRefs>(
    git: &G, refs: &[String],
) -> Result<(), OplogError> {
    check_ref_names(&name_moves(refs)?, |r| git.check_ref_format(r))
}
