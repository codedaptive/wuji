use wuji_types::Oid;

pub(crate) fn snapshot_parents(head: &Oid, previous: Option<&Oid>) -> Vec<Oid> {
    std::iter::once(head).chain(previous).cloned().collect()
}
