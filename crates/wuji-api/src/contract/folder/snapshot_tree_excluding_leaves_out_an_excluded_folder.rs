use crate::contract::tree;
use crate::{GitFolder, GitObjects};
use wuji_types::Exclude;

pub fn snapshot_tree_excluding_leaves_out_an_excluded_folder<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitObjects,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    let base = tree(&g, &[]);
    write("keep", b"yes");
    write("skip/a", b"no");
    let got = g.snapshot_tree_excluding(&base, &[Exclude::Folder("skip".into())]).unwrap();
    assert_eq!(got, tree(&g, &[("keep", b"yes")]));
}
