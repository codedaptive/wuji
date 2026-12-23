use wuji_types::Oid;

pub(crate) fn save_unchanged(tree: &Oid, head_tree: &Oid, head_moved: bool) -> Option<Oid> {
    (tree == head_tree && !head_moved).then(|| head_tree.clone())
}
