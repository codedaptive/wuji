use wuji_types::Oid;

pub(crate) fn is_fast_forward(squash_parents: &[Oid], integration: &Oid) -> bool {
    matches!(squash_parents, [parent] if parent == integration)
}
