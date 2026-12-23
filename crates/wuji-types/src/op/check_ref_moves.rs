use crate::{OplogError, RefMove};

pub fn check_ref_moves(moves: &[RefMove]) -> Result<(), OplogError> {
    for m in moves {
        let reason = if m.refname.is_empty() {
            "is empty"
        } else if m.refname.contains('\0') {
            "holds a NUL"
        } else if !m.refname.starts_with("refs/") {
            "is not a full ref name (it must start with refs/)"
        } else {
            continue;
        };
        return Err(OplogError::BadMove {
            refname: m.refname.clone(),
            reason: reason.to_string(),
        });
    }
    Ok(())
}
