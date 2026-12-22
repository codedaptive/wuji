use super::{check_ref_moves, ref_format_verdict};
use crate::store::{OplogError, RefMove};

pub(crate) fn check_ref_names<G: ?Sized + wuji_api::GitRefs>(git: &G, moves: &[RefMove]) -> Result<(), OplogError> {
    check_ref_moves(moves)?;
    for m in moves {
        ref_format_verdict(
            &m.refname,
            git.check_ref_format(&m.refname).map_err(OplogError::Git)?,
        )?;
    }
    Ok(())
}
