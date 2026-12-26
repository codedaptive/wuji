// codechi:test zut
use crate::{Memory, Node};
use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_link_refuses_child_of_marked_folder() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/marked")).unwrap();
    m.refuse_listing("/marked");
    let before = m.tree();
    assert_eq!(m.write_link(Path::new("/marked/link"), b"target").unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert_eq!(m.tree(), before);
}

type Setup = fn(&Memory, &Path);

#[cfg(unix)]
const STORED: &str = "elsewhere/real";
#[cfg(not(unix))]
const STORED: &str = "elsewhere\\real";

#[test]
fn write_link_keeps_time_and_refuses_a_folder() {
    let path = Path::new("/box/link");
    let rows: [(&str, Setup, Result<u64, ErrorKind>); 4] = [
        ("new", |_, _| {}, Ok(0)),
        (
            "over a file",
            |m, path| {
                m.write_whole(path, b"old").unwrap();
                m.set_mtime(path, 42);
            },
            Ok(42),
        ),
        (
            "over a link",
            |m, path| {
                m.make_link(Path::new("first"), path);
                m.set_link_mtime(path, 7);
            },
            Ok(7),
        ),
        (
            "over a folder",
            |m, path| m.write_whole(&path.join("inside"), b"kept").unwrap(),
            Err(ErrorKind::IsADirectory),
        ),
    ];
    for (name, setup, outcome) in rows {
        let m = Memory::new();
        setup(&m, path);
        let mut expected = m.tree();
        if let Ok(time) = outcome {
            expected.insert("/".into(), Node::Folder(0));
            expected.insert("/box".into(), Node::Folder(0));
            expected.insert(path.into(), Node::Link("elsewhere/real".into(), time));
        }
        let written = m.write_link(path, b"elsewhere/real").map_err(|error| error.kind());
        assert_eq!(written, outcome.map(|_| ()), "{name}");
        assert_eq!(m.tree(), expected, "{name}");
        if outcome.is_ok() {
            let Some(Node::Link(stored, _)) = m.tree().remove(path) else { panic!("{name}") };
            assert_eq!(stored.as_os_str(), OsStr::new(STORED), "{name}");
        }
    }
}
