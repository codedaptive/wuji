// codechi:test zit
#[cfg(unix)]
mod support;

#[cfg(unix)]
#[test]
fn measure_tree_answers_errors_naming_the_entry_that_failed() {
    use std::{fs, io::ErrorKind, os::unix::fs::PermissionsExt, path::PathBuf};
    use wuji_api::FileSystem;

    struct RestoreMode(PathBuf, fs::Permissions);
    impl Drop for RestoreMode {
        fn drop(&mut self) {
            fs::set_permissions(&self.0, self.1.clone()).unwrap();
        }
    }

    let mut failures = Vec::new();
    for (case, unreadable, expected_entry) in [
        ("unreadable root", "tree", "tree"),
        ("unreadable subfolder", "tree/locked", "tree/locked"),
    ] {
        let owner = support::Owner::fresh();
        let expected_entry = owner.root.join(expected_entry);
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
        if !matches!(&actual, Err(error) if error.kind() == ErrorKind::PermissionDenied
            && error.to_string().starts_with(&format!("{}: ", expected_entry.display()))) {
            failures.push(format!("{case}: expected PermissionDenied naming {}, got {actual:?}", expected_entry.display()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
