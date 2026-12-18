use crate::fixture::{commit, repo, special_tree};
use gitio::PathKind;
use std::path::Path;

#[test]
fn path_kind() {
    crate::rows([
        ("file", ("file", Ok(Some(PathKind::File)))),
        ("executable", ("exec", Ok(Some(PathKind::File)))),
        ("link", ("link", Ok(Some(PathKind::File)))),
        ("folder", ("dir", Ok(Some(PathKind::Folder)))),
        ("gitlink", ("sub", Ok(Some(PathKind::Gitlink)))),
        ("absent", ("absent", Ok(None))),
        ("literal spelling", ("./file", Ok(None))),
        ("empty path", ("", Err(None))),
        ("trailing slash", ("dir/", Err(None))),
    ], |(path, expected)| {
        let r = repo();
        let tree = special_tree(&r.git);
        let tip = commit(&r.git, &tree, &[], "tip");
        assert_eq!(r.git.path_kind(&tip, Path::new(path)).map_err(|e| e.code), expected);
    });
}
