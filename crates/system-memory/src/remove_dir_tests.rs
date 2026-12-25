// codechi:test zut
use crate::{Memory, Method};
use std::io::ErrorKind::*;
use std::path::Path;
use wuji_api::FileSystem;

#[test]
fn remove_dir_refusals_leave_the_tree_intact() {
    let m = Memory::new();
    m.create_dir_all(Path::new("/parent/empty")).unwrap();
    m.make_link(Path::new("/parent/empty"), Path::new("/link"));
    let before = m.tree();
    m.fail_once(Method::RemoveDir, PermissionDenied.into());
    for (path, kind) in [
        ("/parent/empty", PermissionDenied), ("/parent", DirectoryNotEmpty),
        ("/link", NotADirectory), ("/missing", NotFound),
    ] {
        assert_eq!(m.remove_dir(Path::new(path)).unwrap_err().kind(), kind, "{path}");
        assert_eq!(m.tree(), before);
    }
}
