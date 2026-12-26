// codechi:test zut
use crate::{state::State, Node};
use std::io::ErrorKind::PermissionDenied;
use std::path::Path;

#[test]
fn refuse_marked_refuses_beneath_any_marked_folder() {
    let mut failed = Vec::new();
    for (row, nodes, marks, dir, expected) in [
        ("marked folder itself", vec![("/a", Node::Folder(0))], vec!["/a"], "/a", Some(PermissionDenied)),
        ("missing dir under marked folder", vec![("/a", Node::Folder(0))], vec!["/a"], "/a/missing", Some(PermissionDenied)),
        ("unmarked folder between it and the mark", vec![("/a", Node::Folder(0)), ("/a/b", Node::Folder(0))], vec!["/a"], "/a/b/missing", Some(PermissionDenied)),
        ("missing marked path", vec![("/a", Node::Folder(0))], vec!["/a/missing"], "/a/missing", None),
        ("marked file", vec![("/a", Node::File(vec![], 0, 0))], vec!["/a"], "/a", None),
    ] {
        if std::panic::catch_unwind(|| {
            let mut state = State::default();
            state.tree.extend(nodes.into_iter().map(|(path, node)| (path.into(), node)));
            state.listing_refused.extend(marks.into_iter().map(Into::into));
            assert_eq!(state.refuse_marked(Path::new(dir)).err().map(|e| e.kind()), expected, "{row}");
        }).is_err() { failed.push(row); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
