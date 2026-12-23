use crate::{protected_move_verdict, GitError, Oid, OplogError, ProtectedRef, RefMove};

pub fn check_protected_moves(
    moves: &[RefMove],
    protected: &[ProtectedRef],
    mut read_ref: impl FnMut(&str) -> Result<Option<Oid>, GitError>,
    mut merge_base: impl FnMut(&Oid, &Oid) -> Result<Option<Oid>, GitError>,
) -> Result<(), OplogError> {
    for m in moves {
        let Some(guard) = protected.iter().find(|p| p.refname == m.refname) else {
            continue;
        };
        let current = read_ref(&m.refname).map_err(OplogError::Git)?;
        let base = match &current {
            Some(cur) if !m.new.is_zero() && m.new != *cur => {
                merge_base(cur, &m.new).map_err(OplogError::Git)?
            }
            _ => None,
        };
        protected_move_verdict(m, guard, current.as_ref(), base.as_ref())?;
    }
    Ok(())
}
