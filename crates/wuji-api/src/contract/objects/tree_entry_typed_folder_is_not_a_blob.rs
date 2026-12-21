use crate::contract::tree;
use crate::GitObjects;
use std::path::Path;
use wuji_types::{EntryKind, TreeEntryError};

pub fn tree_entry_typed_folder_is_not_a_blob<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let t = tree(&g, &[("dir/a", b"text")]);
    assert_eq!(g.tree_entry_typed(&t, Path::new("dir")).unwrap_err(), TreeEntryError::NotABlob {
        path: "dir".into(), kind: EntryKind::Tree,
    });
}
