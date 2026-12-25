// codechi:test zut
use crate::{Memory, Method};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use wuji_api::FileSystem;

#[test]
fn canonicalize_checks_once_before_walking() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/real/sub")).unwrap();
    m.make_link(Path::new("real/sub"), Path::new("/alias"));
    m.fail_once(Method::Canonicalize, ErrorKind::PermissionDenied.into());
    for expected in [Err(ErrorKind::PermissionDenied), Ok(PathBuf::from("/real"))] {
        assert_eq!(m.canonicalize(Path::new("/alias/..")).map_err(|e| e.kind()), expected);
    }
}
