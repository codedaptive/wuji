// codechi:test rit
use wuji_api::GitFolder;
use crate::fixture::repo;
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf, process::Command};
use testkit::test_child;

struct RestorePermissions(PathBuf);

impl Drop for RestorePermissions {
    fn drop(&mut self) {
        fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn unavailable_reason() {
    let id = Command::new("id").arg("-u").output().unwrap();
    assert!(id.status.success());
    assert_ne!(String::from_utf8(id.stdout).unwrap().trim(), "0",
        "unavailable_reason cannot run as root: root can enter a chmod 000 directory");
    let home = repo();
    let output = test_child("unavailable_reason::worker").unwrap()
        .env("HOME", &home.path)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output().unwrap();
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed; 0 failed;"),
        "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let r = repo();
    let folder = r.path.join("inaccessible");
    fs::create_dir(&folder).unwrap();
    let _restore = RestorePermissions(folder.clone());
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o000)).unwrap();
    let error = r.git.status_paths(&folder).unwrap_err();
    assert!(error.args.is_empty(), "{:?}", error.args);
    assert_eq!(error.code, None);
    let reason = error.stderr.strip_prefix("git could not be run: ").expect("missing unavailable prefix");
    assert!(reason.starts_with("git could not be started: "), "{reason}");
    assert!(reason.contains(folder.to_string_lossy().as_ref()), "{reason}");
    assert!(error.is_unavailable());
    assert_eq!(error.unavailable_reason(), Some(reason));
}
