// codechi:test zit
mod support;

use std::io::ErrorKind;
use wuji_api::FileSystem;

#[test]
fn remove_file_on_folder_preserves_system_error() {
    let owner = support::Owner::fresh();
    let folder = owner.root.join("folder");
    std::fs::create_dir(&folder).unwrap();
    #[cfg(target_os = "macos")]
    let want = (ErrorKind::PermissionDenied, 1);
    #[cfg(target_os = "linux")]
    let want = (ErrorKind::IsADirectory, 21);
    #[cfg(windows)]
    let want = (ErrorKind::PermissionDenied, 5);
    let err = owner.system.remove_file(&folder).unwrap_err();
    assert_eq!((err.kind(), err.raw_os_error()), (want.0, Some(want.1)));
    assert!(folder.is_dir());
}
