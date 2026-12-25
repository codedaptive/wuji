// codechi:test zit
#[cfg(unix)]
mod support;

#[cfg(unix)]
#[test]
fn measure_tree_propagates_errors_other_than_not_found() {
    use std::{fs, io::ErrorKind, os::unix::fs::PermissionsExt, path::PathBuf};
    use wuji_api::FileSystem;

    struct RestoreMode(PathBuf, fs::Permissions);
    impl Drop for RestoreMode {
        fn drop(&mut self) {
            fs::set_permissions(&self.0, self.1.clone()).unwrap();
        }
    }

    let mut failures = Vec::new();
    for (case, unreadable) in [("unreadable root", "tree"), ("unreadable subfolder", "tree/locked")] {
        let owner = support::Owner::fresh();
        let unreadable = owner.root.join(unreadable);
        fs::create_dir_all(&unreadable).unwrap();
        fs::write(unreadable.join("a.txt"), "content").unwrap();
        let guard = RestoreMode(unreadable.clone(), fs::metadata(&unreadable).unwrap().permissions());
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(&unreadable).is_ok() {
            eprintln!("skipped: permissions are not enforced for this user; read_dir succeeded on a 0o000 folder");
            return;
        }
        let actual = owner.system.measure_tree(&owner.root.join("tree"), &[]);
        drop(guard);
        if !matches!(&actual, Err(error) if error.kind() == ErrorKind::PermissionDenied) {
            failures.push(format!("{case}: expected PermissionDenied, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
