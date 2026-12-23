use super::{check_ref_moves, ref_format_verdict};
use crate::{GitError, OplogError, RefMove};

pub fn check_ref_names(
    moves: &[RefMove],
    mut check_ref_format: impl FnMut(&str) -> Result<bool, GitError>,
) -> Result<(), OplogError> {
    check_ref_moves(moves)?;
    for m in moves {
        ref_format_verdict(
            &m.refname,
            check_ref_format(&m.refname).map_err(OplogError::Git)?,
        )?;
    }
    Ok(())
}
