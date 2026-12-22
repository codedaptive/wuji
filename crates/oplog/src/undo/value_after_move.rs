use wuji_types::Oid;

pub(crate) fn value_after_move(new: &Oid) -> Option<Oid> {
    if new.is_zero() {
        None
    } else {
        Some(new.clone())
    }
}
