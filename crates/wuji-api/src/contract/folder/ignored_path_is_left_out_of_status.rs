use crate::contract::checkout;
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use std::path::{Path, PathBuf};
use wuji_types::StatusPaths;

pub fn ignored_path_is_left_out_of_status<G, K, W>(
    make: impl Fn() -> (G, K, W),
    ignore: impl Fn(&G, &Path, &str),
) where
    G: GitFolder + GitRepo + GitObjects + GitRefs,
    W: Fn(&str, &[u8]),
{
    let (g, _keep, write) = make();
    checkout(&g);
    for path in ["local-ignored", "kit/zone/new", "kitchen/new", "new"] {
        write(path, b"new");
    }
    for (ignored, untracked) in [
        (&[][..], &["kit/zone/new", "kitchen/new", "local-ignored", "new"][..]),
        (&["local-ignored", "kit"][..], &["kitchen/new", "new"][..]),
    ] {
        for path in ignored {
            ignore(&g, g.repo(), path);
        }
        assert_eq!(g.status_paths(g.repo()).unwrap(), StatusPaths {
            changed: vec![], untracked: untracked.iter().map(PathBuf::from).collect(), conflicted: vec![],
        });
    }
}
