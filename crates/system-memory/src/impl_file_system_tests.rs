// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use std::io::ErrorKind::*;
use wuji_types::BuildDirClone;

#[test]
fn read_follows_chain() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/file"), b"ok").unwrap();
    m.make_link(Path::new("dir/file"), Path::new("/first"));
    m.make_link(Path::new("first"), Path::new("/second"));
    assert_eq!(m.read(Path::new("/second")).unwrap().unwrap(), b"ok");
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert_eq!(m.read(Path::new("/link")).unwrap_err().kind(), IsADirectory);
}

#[test]
fn write_whole_blocked_parent() {
    let m = Memory::new();
    m.write_whole(Path::new("/a"), b"a").unwrap();
    assert_eq!(m.write_whole(Path::new("/a/b"), b"b").unwrap_err().kind(), NotADirectory);
}

#[test]
fn append_line_intact_tail() {
    let m = Memory::new();
    let path = Path::new("/log");
    for want in [b"a\n".as_slice(), b"a\na\n"] {
        m.append_line(path, b"a").unwrap();
        assert_eq!(m.read(path).unwrap().unwrap(), want);
    }
}

#[test]
fn remove_file_link_not_folder() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/dir")).unwrap();
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert!(m.remove_file(Path::new("/link")).unwrap());
    assert_eq!(m.remove_file(Path::new("/dir")).unwrap_err().kind(), IsADirectory);
}

#[test]
fn rename_errors() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/dest/sub")).unwrap();
    m.create_dir_all(Path::new("/src")).unwrap();
    for (from, error) in [("/missing", NotFound), ("/src", DirectoryNotEmpty)] {
        assert_eq!(m.rename(Path::new(from), Path::new("/dest")).unwrap_err().kind(), error);
    }
}

#[test]
fn create_dir_all_blocked() {
    let m = Memory::new();
    m.write_whole(Path::new("/a"), b"").unwrap();
    assert_eq!(m.create_dir_all(Path::new("/a/b")).unwrap_err().kind(), NotADirectory);
}

#[test]
fn list_link_and_file() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/sub/file"), b"").unwrap();
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert_eq!(m.list(Path::new("/link")).unwrap().unwrap(), ["sub"]);
    assert_eq!(m.list(Path::new("/dir/sub/file")).unwrap_err().kind(), NotADirectory);
}

#[test]
fn entry_lengths() {
    let m = Memory::new();
    m.make_link(Path::new("target"), Path::new("/d/link"));
    for (path, len) in [("/d", 0), ("/d/link", 6)] {
        assert_eq!(m.entry(Path::new(path)).unwrap().unwrap().len, len, "{path}");
    }
}

#[test]
fn remove_tree_leaves_target() {
    let m = Memory::new();
    m.write_whole(Path::new("/dir/a"), b"a").unwrap();
    m.make_link(Path::new("dir"), Path::new("/link"));
    assert!(m.remove_tree(Path::new("/link")).unwrap());
    assert_eq!(m.read(Path::new("/dir/a")).unwrap().unwrap(), b"a");
}

#[test]
fn clone_tree_refusals() {
    let m = Memory::new();
    let copy = |dir| m.clone_tree(Path::new("/p"), Path::new("/f"), dir);
    m.make_link(Path::new("target"), Path::new("/f/build"));
    for (dir, why) in [
        ("../out", r#"build dir "../out" is not a relative path inside the folder"#),
        ("build/out", r#"the folder's "build", an ancestor of build dir "build/out", is a symlink; nothing copied"#),
        ("build/out", r#"the parent's "build", an ancestor of build dir "build/out", is a symlink; nothing copied"#),
        ("build", r#"the parent's build dir "build" is a symlink; a clone would point into the parent"#),
    ] {
        assert_eq!(copy(dir), BuildDirClone::Refused { dir: dir.into(), why: why.into() });
        if dir == "build/out" {
            m.make_link(Path::new("target"), Path::new("/p/build"));
        }
    }
}

#[test]
fn free_bytes_errors() {
    for (path, error) in [("/missing", NotFound), ("/a\0b", InvalidInput)] {
        assert_eq!(Memory::new().free_bytes(Path::new(path)).unwrap_err().kind(), error);
    }
}

#[test]
fn volume_of_missing() {
    assert_eq!(Memory::new().volume_of(Path::new("/missing")).unwrap_err().kind(), NotFound);
}
