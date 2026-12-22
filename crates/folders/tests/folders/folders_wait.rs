// codechi:test rit
//! Request folder creation waits for the live folders lock or refuses without changing its holder.
use crate::support::{run, setup, Fixture};
use folders::{make_request_folder_waiting, FolderError, FolderKind, FolderRecord};
use oplog::{acquire_lock, host_name, release_lock, KillPidProbe, LockError, LockName, LockRecord};
use std::{fs, thread, time::Duration};

#[test]
fn holder_released_within_the_bound_allows_request_creation() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let holder = LockRecord { start: None, pid: std::process::id(), host: host_name().unwrap(), key: "other-command".into(), since: 123 };
    let held = acquire_lock(&f.common, &LockName::Folders, &holder, &KillPidProbe).unwrap();
    let lock_path = held.path.clone();
    let release = thread::spawn(move || {
        thread::sleep(Duration::from_millis(300));
        release_lock(&held).unwrap();
    });
    let path = f.repo.path.join("request");
    let result = make_request_folder_waiting(
        &setup(&f.git, &path), "red", "one", &["kit/zone".into()], Duration::from_secs(20),
    );
    release.join().unwrap();
    assert_eq!(result.unwrap(), FolderRecord {
        kind: FolderKind::Request, zone: "red".into(), request: Some("one".into()), base: f.head.clone(),
        work_order_paths: vec!["kit/zone".into()], needed_paths: vec![], parent: Some("zone/red".into()),
    });
    assert!(!lock_path.exists());
}

#[test]
fn holder_kept_past_the_bound_refuses_without_creating_a_request() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let holder = LockRecord { start: None, pid: std::process::id(), host: host_name().unwrap(), key: "other-command".into(), since: 123 };
    let held = acquire_lock(&f.common, &LockName::Folders, &holder, &KillPidProbe).unwrap();
    let before = fs::read(&held.path).unwrap();
    let path = f.repo.path.join("not-request");
    let error = make_request_folder_waiting(
        &setup(&f.git, &path), "red", "one", &["kit/zone".into()], Duration::from_millis(200),
    ).unwrap_err();
    match error {
        FolderError::Lock(LockError::Held { path, holder: actual, .. }) => {
            assert_eq!(path, held.path);
            assert_eq!(actual, holder);
        }
        other => panic!("expected held folders lock: {other:?}"),
    }
    assert_eq!(fs::read(&held.path).unwrap(), before);
    assert!(!path.exists());
    assert_eq!(f.git.read_ref("refs/heads/req/red/one").unwrap(), None);
    release_lock(&held).unwrap();
}
