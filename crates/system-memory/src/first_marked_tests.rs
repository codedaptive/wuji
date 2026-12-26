// codechi:test zut
use crate::{state::State, Node};
use std::path::{Path, PathBuf};

#[test]
fn first_marked_finds_the_outermost_marked_folder() {
    let mut failed = Vec::new();
    let folders = || vec![("/a", Node::Folder(0)), ("/a/b", Node::Folder(0)), ("/a/b/c", Node::Folder(0))];
    for (row, nodes, marks, path, expected) in [
        ("itself marked", folders(), vec!["/a/b/c"], "/a/b/c", Some("/a/b/c")),
        ("marked grand-ancestor, nearer folders unmarked", folders(), vec!["/a"], "/a/b/c", Some("/a")),
        ("two marks", folders(), vec!["/a", "/a/b"], "/a/b/c", Some("/a")),
        ("missing path under a marked folder", folders(), vec!["/a/b"], "/a/b/missing/x", Some("/a/b")),
        ("mark on a missing path", folders(), vec!["/a/missing"], "/a/missing", None),
        ("mark on a file", vec![("/a", Node::File(vec![], 0, 0))], vec!["/a"], "/a", None),
        ("nothing marked", folders(), vec![], "/a/b/c", None),
    ] {
        if std::panic::catch_unwind(|| {
            let mut state = State::default();
            state.tree.extend(nodes.into_iter().map(|(path, node)| (path.into(), node)));
            state.listing_refused.extend(marks.into_iter().map(PathBuf::from));
            assert_eq!(state.first_marked(Path::new(path)), expected.map(PathBuf::from), "{row}");
        }).is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
