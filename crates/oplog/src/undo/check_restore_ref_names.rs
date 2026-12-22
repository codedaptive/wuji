use super::name_moves;
use crate::apply::check_ref_names;
use crate::store::OplogError;

pub fn check_restore_ref_names<G: ?Sized + wuji_api::GitRefs>(git: &G, refs: &[String]) -> Result<(), OplogError> {
    check_ref_names(git, &name_moves(refs)?)
}
