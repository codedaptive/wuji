use crate::folder_head::FolderHead;
use std::collections::BTreeMap;
use wuji_types::Oid;

pub(crate) fn folder_head_pair(
    head: &FolderHead, refs: &BTreeMap<String, Oid>,
) -> (Option<String>, Option<Oid>) {
    match head {
        FolderHead::Branch(name) => (Some(name.clone()), refs.get(name).cloned()),
        FolderHead::Detached(id) => (None, (!id.is_zero()).then(|| id.clone())),
    }
}
