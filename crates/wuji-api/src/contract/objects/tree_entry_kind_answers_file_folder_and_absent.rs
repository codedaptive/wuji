use crate::contract::tree;
use crate::GitObjects;
use std::path::Path;
use wuji_types::TreeEntryKind;

pub fn tree_entry_kind_answers_file_folder_and_absent<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("dir/a", b"text")]);
    assert_eq!(g.tree_entry_kind(&t, Path::new("dir/a")).unwrap(), Some(TreeEntryKind::File));
    assert_eq!(g.tree_entry_kind(&t, Path::new("dir")).unwrap(), Some(TreeEntryKind::Folder));
    assert_eq!(g.tree_entry_kind(&t, Path::new("missing")).unwrap(), None);
}
