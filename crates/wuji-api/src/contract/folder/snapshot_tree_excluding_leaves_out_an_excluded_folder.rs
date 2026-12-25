use crate::contract::tree;
use crate::{GitFolder, GitObjects};
use wuji_types::Exclude;

type Case<'a> = (&'a str, &'a str, &'a [(&'a str, &'a [u8])], &'a [(&'a str, &'a [u8])]);

pub fn snapshot_tree_excluding_leaves_out_an_excluded_folder<G, K, W>(make: impl Fn() -> (G, K, W))
where
    G: GitFolder + GitObjects,
    W: Fn(&str, &[u8]),
{
    let cases: [Case; 3] = [
        ("top folder", "skip", &[("keep", b"yes"), ("skip/a", b"no")], &[("keep", b"yes")]),
        ("nested folder", "build/out", &[("a/build/out/x", b"no"),
            ("a/build/outer/x", b"yes"), ("build/out/y", b"no")], &[("a/build/outer/x", b"yes")]),
        ("file named folder", "skip", &[("skip", b"yes")], &[("skip", b"yes")]),
    ];
    for (name, folder, working, expected) in cases {
        let (g, _keep, write) = make();
        let base = tree(&g, &[]);
        for (path, bytes) in working {
            write(path, bytes);
        }
        let got = g.snapshot_tree_excluding(&base, &[Exclude::Folder(folder.into())]).unwrap();
        assert_eq!(got, tree(&g, expected), "{name}");
    }
}
