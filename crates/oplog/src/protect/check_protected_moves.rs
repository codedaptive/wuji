use wuji_types::ProtectedRef;
use super::protected_move_verdict;
use crate::store::{read_ref_value, OplogError, RefMove};

pub(crate) fn check_protected_moves<G: ?Sized + wuji_api::GitRefs + wuji_api::GitHistory>(
    git: &G,
    moves: &[RefMove],
    protected: &[ProtectedRef],
) -> Result<(), OplogError> {
    for m in moves {
        let Some(guard) = protected.iter().find(|p| p.refname == m.refname) else {
            continue;
        };
        let current = read_ref_value(git, &m.refname)?;
        let merge_base = match &current {
            Some(cur) if !m.new.is_zero() && m.new != *cur => {
                git.merge_base(cur, &m.new).map_err(OplogError::Git)?
            }
            _ => None,
        };
        protected_move_verdict(m, guard, current.as_ref(), merge_base.as_ref())?;
    }
    Ok(())
}
