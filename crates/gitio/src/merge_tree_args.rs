use wuji_types::Oid;

pub(crate) fn merge_tree_args(
    attr_source: &Oid,
    merge_base: Option<&Oid>,
    ours: &Oid,
    theirs: &Oid,
) -> Vec<String> {
    let _ = (attr_source, merge_base, ours, theirs);
    Vec::new()
}
