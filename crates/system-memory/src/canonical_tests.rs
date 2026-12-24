// codechi:test zut
use crate::{canonical::canonical, state::State, Node};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[test]
fn canonical_walks_the_existing_tree() {
    let mut state = State::default();
    state.tree.extend([
        (PathBuf::from("/a"), Node::Folder(0)),
        (PathBuf::from("/a/sub"), Node::Folder(0)),
        (PathBuf::from("/a/sub/b"), Node::File(vec![], 0, 0)),
        (PathBuf::from("/link"), Node::Link("/a/sub".into(), 0)),
        (PathBuf::from("/a/relative"), Node::Link("sub".into(), 0)),
        (PathBuf::from("/loop"), Node::Link("/loop".into(), 0)),
    ]);

    for (input, expected) in [
        ("/a/sub/b", Ok("/a/sub/b")),
        ("/link/b", Ok("/a/sub/b")),
        ("/a/relative/b", Ok("/a/sub/b")),
        ("/link/..", Ok("/a")),
        ("/a/../link/b", Ok("/a/sub/b")),
        ("/link/missing", Err(ErrorKind::NotFound)),
        ("/a/sub/b/child", Err(ErrorKind::NotADirectory)),
        ("/loop", Err(ErrorKind::Other)),
    ] {
        let actual = canonical(&state, Path::new(input)).map_err(|error| error.kind());
        assert_eq!(actual, expected.map(PathBuf::from), "{input}");
    }
}
