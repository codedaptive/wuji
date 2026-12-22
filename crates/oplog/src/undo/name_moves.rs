use wuji_types::Oid;

use crate::store::{OplogError, RefMove};

pub(crate) fn name_moves(refs: &[String]) -> Result<Vec<RefMove>, OplogError> {
    let zero = Oid::parse("0000000000000000000000000000000000000000").map_err(OplogError::Git)?;
    Ok(refs
        .iter()
        .map(|r| RefMove {
            refname: r.clone(),
            old: None,
            new: zero.clone(),
        })
        .collect())
}
