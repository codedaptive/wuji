use crate::contract::commit;
use crate::GitObjects;
use std::path::Path;
use wuji_types::TreeEntryKind::{self, File, NestedRepository};
use wuji_types::{EntryKind, Oid, TreeEntryError};

pub fn tree_entry_typed_gitlink_is_not_a_blob<G, K>(
    make: impl Fn() -> (G, K),
    typed: impl Fn(&G, &[(&str, TreeEntryKind, &[u8])]) -> Oid,
) where
    G: GitObjects,
{
    let (g, _keep) = make();
    let pinned = commit(&g, &[("a", b"one")], &[], "pinned\n");
    let t = typed(&g, &[("a", File, b"one"), ("sub", NestedRepository, pinned.as_str().as_bytes())]);
    assert_eq!(
        g.tree_entry_typed(&t, Path::new("sub")),
        Err(TreeEntryError::NotABlob { path: "sub".into(), kind: EntryKind::Commit }),
    );
    assert!(g.tree_entry(&t, Path::new("sub")).is_err());
}
