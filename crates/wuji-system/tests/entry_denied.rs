// codechi:test zit
#[cfg(unix)]
mod support;

#[cfg(unix)]
fn permissions_enforced(dir: &std::path::Path) -> bool {
    std::fs::read_dir(dir).is_err()
}

#[cfg(unix)]
#[test]
fn entry_under_an_unsearchable_parent_is_a_permission_error() {
    use std::{fs, io::ErrorKind, os::unix::fs::PermissionsExt, path::PathBuf};
    use wuji_api::FileSystem;

    struct RestoreMode(PathBuf, fs::Permissions);
    impl Drop for RestoreMode {
        fn drop(&mut self) {
            fs::set_permissions(&self.0, self.1.clone()).unwrap();
        }
    }

    let owner = support::Owner::fresh();
    let parent = owner.root.join("parent");
    let folder = parent.join("folder");
    fs::create_dir_all(&folder).unwrap();
    let _guard = RestoreMode(parent.clone(), fs::metadata(&parent).unwrap().permissions());
    fs::set_permissions(&parent, fs::Permissions::from_mode(0o000)).unwrap();
    if !permissions_enforced(&parent) {
        eprintln!("skipped: permissions are not enforced for this user; read_dir succeeded on a 0o000 folder");
        return;
    }
    assert_eq!(owner.system.entry(&folder).unwrap_err().kind(), ErrorKind::PermissionDenied);
}
