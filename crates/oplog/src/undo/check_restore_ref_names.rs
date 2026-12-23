use super::name_moves;
use wuji_types::check_ref_names;
use crate::store::OplogError;

pub fn check_restore_ref_names<G: ?Sized + wuji_api::GitRefs>(git: &G, refs: &[String]) -> Result<(), OplogError> {
    check_ref_names(&name_moves(refs)?, |r| git.check_ref_format(r))
}
