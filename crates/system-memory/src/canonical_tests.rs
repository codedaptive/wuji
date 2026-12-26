// codechi:test zut
use crate::{canonical::canonical, state::State, Node};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[test]
fn canonical_refuses_a_name_beneath_a_marked_folder() {
    use crate::Memory;
    use wuji_api::FileSystem;

    let m = Memory::new();
    m.write_whole(Path::new("/m/f"), b"file").unwrap();
    m.create_dir_all(Path::new("/m/sub")).unwrap();
    m.create_dir_all(Path::new("/out")).unwrap();
    m.make_link(Path::new("/out"), Path::new("/m/lnk"));
    m.make_link(Path::new("/m/f"), Path::new("/link"));
    m.refuse_listing("/m");
    let mut failed = Vec::new();
    for (input, expected) in [
        ("/m", Ok("/m")),
        ("/m/f", Err(ErrorKind::PermissionDenied)),
        ("/m/missing", Err(ErrorKind::PermissionDenied)),
        ("/m/sub", Err(ErrorKind::PermissionDenied)),
        ("/m/lnk", Err(ErrorKind::PermissionDenied)),
        ("/link", Err(ErrorKind::PermissionDenied)),
    ] {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let actual = m.canonicalize(Path::new(input)).map_err(|error| error.kind());
            assert_eq!(actual, expected.map(PathBuf::from), "{input}");
        })).is_err() { failed.push(input); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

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
