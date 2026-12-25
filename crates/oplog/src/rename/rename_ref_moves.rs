use wuji_types::{zero_oid_like, Oid, OplogError, RefMove};

use super::renamed_ref_name;

pub(crate) fn rename_ref_moves(refs: &[(Oid, String)]) -> Result<Vec<RefMove>, OplogError> {
    let mut moves = Vec::with_capacity(refs.len() * 2);
    for (oid, old) in refs {
        let Some(new) = renamed_ref_name(old) else { continue };
        moves.push(RefMove { refname: new, old: None, new: oid.clone() });
        moves.push(RefMove { refname: old.clone(), old: Some(oid.clone()), new: zero_oid_like(oid)? });
    }
    Ok(moves)
}
