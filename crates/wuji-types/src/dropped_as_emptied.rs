use crate::Oid;

pub fn dropped_as_emptied<E>(
    merged_tree: &Oid,
    running_tip_tree: &Oid,
    source_tree: &Oid,
    parent_tree: impl FnOnce() -> Result<Oid, E>,
) -> Result<bool, E> {
    Ok(merged_tree == running_tip_tree && parent_tree()? != *source_tree)
}
