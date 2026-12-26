// codechi:test zut
use crate::Memory;
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn append_line_refuses_child_of_marked_folder() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/marked")).unwrap();
    m.refuse_listing("/marked");
    let before = m.tree();
    assert_eq!(m.append_line(Path::new("/marked/file"), b"line").unwrap_err().kind(), ErrorKind::PermissionDenied);
    assert_eq!(m.tree(), before);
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
fn append_line_preserves_the_executable_mark() {
    for (name, executable, bytes, flags) in [
        ("existing", true, b"start\nline\n".as_slice(), 1),
        ("new", false, b"line\n".as_slice(), 0),
    ] {
        let m = Memory::new();
        let path = Path::new("/log");
        if executable {
            m.write_whole_executable(path, b"start\n").unwrap();
        }
        m.append_line(path, b"line").unwrap();
        assert_eq!(m.tree()[path], crate::Node::File(bytes.to_vec(), 0, flags), "{name}");
    }
}
