use crate::{check_full_ref_name, OplogError, RefMove};

pub fn check_ref_moves(moves: &[RefMove]) -> Result<(), OplogError> {
    for m in moves {
        let reason = if m.refname.is_empty() {
            "is empty".to_string()
        } else if m.refname.contains('\0') {
            "holds a NUL".to_string()
        } else if let Err(e) = check_full_ref_name(&m.refname) {
            e.to_string()
        } else {
            continue;
        };
        return Err(OplogError::BadMove {
            refname: m.refname.clone(),
            reason,
        });
    }
    Ok(())
}
