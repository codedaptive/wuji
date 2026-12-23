use wuji_types::Oid;

pub(crate) fn same_at_paths(pairs: &[(Option<Oid>, Option<Oid>)]) -> bool {
    !pairs.is_empty() && pairs.iter().all(|(request, zone)| request == zone)
}
