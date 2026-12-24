use wuji_types::{Oid, RefMove};

pub(crate) fn intended(moves: &[RefMove], refname: &str, old: Oid, new: Oid) -> bool {
    let old = (!old.is_zero()).then_some(old);
    moves.iter().any(|m| m.refname == refname && m.old == old && m.new == new)
}
