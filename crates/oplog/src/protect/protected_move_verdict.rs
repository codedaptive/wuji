use wuji_types::Oid;

use wuji_types::ProtectedRef;
use crate::store::{OplogError, RefMove};

pub(crate) fn protected_move_verdict(
    m: &RefMove,
    guard: &ProtectedRef,
    current: Option<&Oid>,
    merge_base: Option<&Oid>,
) -> Result<(), OplogError> {
    let refused = || OplogError::Protected {
        refname: m.refname.clone(),
        current: current.cloned(),
        new: m.new.clone(),
        by: guard.by.clone(),
    };
    if m.new.is_zero() {
        return Err(refused());
    }
    match current {
        None => Ok(()),
        Some(cur) if *cur == m.new || merge_base == Some(cur) => Ok(()),
        Some(_) => Err(refused()),
    }
}
