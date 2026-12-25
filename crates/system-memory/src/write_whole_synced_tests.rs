// codechi:test zut
use crate::{Memory, Method, Node};
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn write_whole_synced_replaces_only_after_its_own_check() {
    let m = Memory::new();
    let path = Path::new("/file");
    m.write_whole_executable(path, b"a").unwrap();
    m.set_mtime(path, 42);
    m.fail_once(Method::WriteWholeSynced, ErrorKind::PermissionDenied.into());
    for (result, bytes, mark) in [(Err(ErrorKind::PermissionDenied), b"a", 1), (Ok(()), b"b", 0)] {
        assert_eq!(m.write_whole_synced(path, b"b").map_err(|e| e.kind()), result);
        assert_eq!(m.tree()[path], Node::File(bytes.to_vec(), 42, mark));
    }
}
