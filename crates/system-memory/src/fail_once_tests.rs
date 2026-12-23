// codechi:test zut
use crate::Memory;
use std::path::Path;
use wuji_api::FileSystem;
use crate::Method;
use std::io;
use wuji_types::BuildDirClone;

#[test]
fn fail_once_preserves_os_error_and_consumes_only_matching_method() {
    let m = Memory::new();
    let path = Path::new("/file");
    for method in [Method::Read, Method::Entry, Method::WriteWhole] {
        m.fail_once(method, io::Error::from_raw_os_error(13));
        assert_eq!(m.list(Path::new("/absent")).unwrap(), None);
        let call = || match method {
            Method::Read => m.read(path).map(drop),
            Method::Entry => m.entry(path).map(drop),
            _ => m.write_whole(path, b"new"),
        };
        assert_eq!(call().unwrap_err().raw_os_error(), Some(13), "{method:?}");
        assert!(call().is_ok(), "{method:?}");
    }
    m.fail_once(Method::CloneTree, io::Error::other("denied"));
    let clone = || m.clone_tree(path, path, "out");
    assert_eq!(clone(), BuildDirClone::Refused { dir: "out".into(), why: "denied".into() });
    assert_eq!(clone(), BuildDirClone::Absent { dir: "out".into() });
}
