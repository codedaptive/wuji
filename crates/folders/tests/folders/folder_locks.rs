// codechi:test zit
use super::attempt_support::{try_ref, Attempts};
use super::maintenance_support::{caller, ACTOR, ORIGIN};
use crate::support::{run, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::{make_request_folder_waiting, make_zone_folder_waiting, move_folder_with_receipts, need_waiting, remake_orphans, set_zone_paths_waiting, FolderError, RemakeStopped};
use folders::make::read_folder_record;
use folders::record::record_path;
use gitio::Git;
use oplog::{acquire_lock, host_name, release_lock, AcquiredLock, KillPidProbe, LockName, LockRecord};
use std::{fs, path::Path, sync::mpsc, thread, time::{Duration, Instant}};

fn hold(f: &Fixture, name: &str) -> AcquiredLock {
    let holder = LockRecord { pid: std::process::id(), host: host_name().unwrap(), key: "folder-lock-test".into(), since: 123, start: None };
    acquire_lock(&f.common, &LockName::Folder(name.into()), &holder, &KillPidProbe).unwrap()
}

fn wait_for(mut ready: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while !ready() {
        assert!(Instant::now() < deadline, "timed out waiting for store step");
        thread::sleep(Duration::from_millis(10));
    }
}

fn request(f: &Fixture, name: &str, branch: &str) -> std::path::PathBuf {
    let path = f.repo.path.join(name);
    make_request_folder_waiting(&setup(&f.git, &path), "red", branch, &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    path
}

fn has_record_path(dir: &Path, path: &str, needed: bool) -> bool {
    read_folder_record(dir).ok().flatten().is_some_and(|r| {
        if needed { r.needed_paths.iter().any(|p| p == path) }
        else { r.work_order_paths.iter().any(|p| p == path) }
    })
}

#[test]
fn make_releases_store_lock_before_folder_fill() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let a = f.repo.path.join("A");
    let admin = f.common.join("worktrees/A");
    let held = hold(&f, "A");
    let (tx, rx) = mpsc::channel();
    let git = Git::new(&f.repo.path);
    let folder = a.clone();
    let worker = thread::spawn(move || {
        tx.send(make_request_folder_waiting(&setup(&git, &folder), "red", "one", &["kit/zone".into()], FOLDERS_WAIT)).unwrap();
    });
    wait_for(|| record_path(&admin).exists());
    assert_eq!(f.git.read_ref("refs/heads/req/red/one").unwrap(), Some(f.head.clone()));
    assert_eq!(f.git.git_dir(&a).unwrap().file_name().unwrap(), "A");
    assert!(rx.try_recv().is_err());
    let b = f.repo.path.join("B");
    make_request_folder_waiting(&setup(&f.git, &b), "red", "two", &["kit/zone".into()], Duration::from_secs(3)).unwrap();
    assert_eq!(fs::read(b.join("kit/zone/file")).unwrap(), b"zone\n");
    assert!(!a.join("kit/zone/file").exists());
    release_lock(&held).unwrap();
    rx.recv_timeout(Duration::from_secs(20)).unwrap().unwrap();
    worker.join().unwrap();
    assert_eq!(fs::read(a.join("kit/zone/file")).unwrap(), b"zone\n");
}

#[test]
fn need_on_another_folder_completes_while_a_is_locked() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    request(&f, "A", "one");
    let b = request(&f, "B", "two");
    let held = hold(&f, "A");
    let result = need_waiting(&f.git, &b, &["needed".into()], "test", &KillPidProbe, Duration::ZERO).unwrap();
    assert_eq!(result.record.needed_paths, ["needed"]);
    assert_eq!(fs::read(b.join("needed/file")).unwrap(), b"needed\n");
    release_lock(&held).unwrap();
}

#[test]
fn remove_holds_store_lock_until_folder_lock_is_released() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let a = request(&f, "A", "one");
    let held = hold(&f, "A");
    let (tx, rx) = mpsc::channel();
    let git = Git::new(&f.repo.path);
    let common = f.common.clone();
    let folder = a.clone();
    let worker = thread::spawn(move || {
        let answer = caller(&git, &common, || folders::remove_set_aside(&git, &folder, true, &[], None, &|_| false, ORIGIN, "test", &KillPidProbe, FOLDERS_WAIT));
        tx.send(answer).unwrap();
    });
    wait_for(|| f.common.join("wuji/locks/folders.lock").exists());
    assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
    assert!(a.join("kit/zone/file").exists());
    release_lock(&held).unwrap();
    let (removed, aside) = rx.recv_timeout(Duration::from_secs(20)).unwrap().unwrap();
    worker.join().unwrap();
    assert_eq!(removed, folders::Removed::Present { kept: None });
    assert!(!a.exists());
    assert!(folders::finish_set_aside(&aside).is_empty());
}

#[test]
fn checkout_with_removed_record_touches_nothing() {
    let f = Fixture::new();
    run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
    let a = request(&f, "A", "one");
    let admin = f.git.git_dir(&a).unwrap();
    let local = Git::new(&a);
    let cone = run(&local, &["sparse-checkout", "list"]);
    let index = fs::read(admin.join("index")).unwrap();
    let held = hold(&f, "A");
    let (tx, rx) = mpsc::channel();
    let git = Git::new(&f.repo.path);
    let folder = a.clone();
    let worker = thread::spawn(move || {
        tx.send(need_waiting(&git, &folder, &["needed".into()], "test", &KillPidProbe, FOLDERS_WAIT)).unwrap();
    });
    wait_for(|| has_record_path(&admin, "needed", true));
    assert!(rx.try_recv().is_err());
    fs::remove_file(record_path(&admin)).unwrap();
    release_lock(&held).unwrap();
    let answer = rx.recv_timeout(Duration::from_secs(20)).unwrap();
    worker.join().unwrap();
    assert!(matches!(answer, Err(FolderError::RemovedMeanwhile { folder }) if folder == a));
    assert_eq!(run(&local, &["sparse-checkout", "list"]), cone);
    assert_eq!(fs::read(admin.join("index")).unwrap(), index);
    assert_eq!(fs::read(a.join("kit/zone/file")).unwrap(), b"zone\n");
    assert!(!a.join("needed/file").exists());
}

#[test]
fn set_zone_paths_and_move_wait_without_holding_store_lock() {
    let f = Fixture::new();
    let a = f.repo.path.join("A");
    make_zone_folder_waiting(&setup(&f.git, &a), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    let admin = f.git.git_dir(&a).unwrap();
    write(&f.repo.path, "needed/file", b"new\n");
    run(&f.git, &["add", "needed/file"]);
    run(&f.git, &["commit", "-m", "new target"]);
    let new = f.git.rev_parse("HEAD").unwrap().unwrap();
    let held = hold(&f, "A");
    let (paths_tx, paths_rx) = mpsc::channel();
    let git = Git::new(&f.repo.path);
    let folder = a.clone();
    let paths_worker = thread::spawn(move || {
        paths_tx.send(set_zone_paths_waiting(&git, &folder, &["needed".into()], &KillPidProbe, FOLDERS_WAIT)).unwrap();
    });
    wait_for(|| has_record_path(&admin, "needed", false));
    let (move_tx, move_rx) = mpsc::channel();
    let git = Git::new(&f.repo.path);
    let folder = a.clone();
    let old = f.head.clone();
    let target = new.clone();
    let common = f.common.clone();
    let move_worker = thread::spawn(move || {
        let result = oplog::with_lock(&git, &common, &LockName::Join("red".into()), "test", &KillPidProbe, || {
            oplog::recover(&git, &common).map_err(FolderError::Oplog)?;
            move_folder_with_receipts(&git, &folder, &old, &target, true, "test", None, &|_| false, &KillPidProbe, FOLDERS_WAIT)
        });
        move_tx.send(result).unwrap();
    });
    assert!(paths_rx.recv_timeout(Duration::from_millis(200)).is_err());
    assert!(move_rx.recv_timeout(Duration::from_millis(200)).is_err());
    let record = LockRecord { pid: std::process::id(), host: host_name().unwrap(), key: "store-free".into(), since: 123, start: None };
    let store = acquire_lock(&f.common, &LockName::Folders, &record, &KillPidProbe).unwrap();
    release_lock(&store).unwrap();
    release_lock(&held).unwrap();
    paths_rx.recv_timeout(Duration::from_secs(20)).unwrap().unwrap();
    move_rx.recv_timeout(Duration::from_secs(20)).unwrap().unwrap();
    paths_worker.join().unwrap();
    move_worker.join().unwrap();
    assert_eq!(f.git.read_ref("refs/heads/zone/red").unwrap(), Some(new));
    assert_eq!(fs::read(a.join("needed/file")).unwrap(), b"new\n");
}

#[test]
fn set_zone_paths_checkout_includes_need_written_between_steps() {
    let f = Fixture::new();
    let a = f.repo.path.join("A");
    make_zone_folder_waiting(&setup(&f.git, &a), "red", &["kit/zone".into()], Some(&f.head), FOLDERS_WAIT).unwrap();
    let admin = f.git.git_dir(&a).unwrap();
    let held = hold(&f, "A");
    let git = Git::new(&f.repo.path);
    let folder = a.clone();
    let paths_worker = thread::spawn(move || {
        set_zone_paths_waiting(&git, &folder, &["kit/dependency".into()], &KillPidProbe, Duration::from_secs(120))
    });
    wait_for(|| has_record_path(&admin, "kit/dependency", false));
    wait_for(|| !f.common.join("wuji/locks/folders.lock").exists());
    let need = need_waiting(&f.git, &a, &["needed".into()], "test", &KillPidProbe, Duration::ZERO);
    assert!(matches!(need, Err(FolderError::Lock(_))));
    assert!(has_record_path(&admin, "needed", true));
    release_lock(&held).unwrap();
    paths_worker.join().unwrap().unwrap();
    let cone = f.git.sparse_list(&a).unwrap();
    assert!(cone.contains(&"kit/dependency".into()));
    assert!(cone.contains(&"needed".into()));
    assert_eq!(fs::read(a.join("kit/dependency/file")).unwrap(), b"dependency\n");
    assert_eq!(fs::read(a.join("needed/file")).unwrap(), b"needed\n");
}

#[test]
fn attempt_store_refusal_carries_all_earlier_checkout_failures_in_order() {
    let a = Attempts::new();
    fs::create_dir_all(a.folder(3)).unwrap();
    fs::write(a.folder(3).join("occupied"), b"occupied").unwrap();
    let first = hold(&a.f, "try-1");
    let second = hold(&a.f, "try-2");
    let stopped: folders::AttemptsStopped = folders::make_attempts_waiting(
        &setup(&a.f.git, &a.dir), "red", "one", &["kit/zone".into()], 3, Duration::ZERO,
    ).unwrap_err();
    assert!(matches!(stopped.refusal, FolderError::NotAFolder { path, .. } if path == a.folder(3)));
    assert_eq!(stopped.checkouts.iter().map(|(k, _)| *k).collect::<Vec<_>>(), vec![1, 2]);
    assert!(stopped.checkouts.iter().all(|(_, error)| matches!(error, FolderError::Lock(_))));
    release_lock(&first).unwrap();
    release_lock(&second).unwrap();
}

#[test]
fn a_locked_second_orphan_reports_the_first_remade_and_leaves_the_second_unchanged() {
    let a = Attempts::with(2);
    a.trysnap(1, true);
    a.trysnap(2, true);
    a.orphan(1);
    a.orphan(2);
    let before = run(&a.local(2), &["ls-files", "--stage", "-z"]);
    let admin = a.f.git.git_dir(&a.folder(2)).unwrap();
    let held = hold(&a.f, admin.file_name().unwrap().to_str().unwrap());
    match remake_orphans(&a.f.git, "red", "one", ACTOR, &KillPidProbe, Duration::ZERO) {
        Err(RemakeStopped { remade, error: FolderError::Lock(_) }) => assert_eq!(remade, vec![a.folder(1)]),
        other => panic!("expected lock refusal after first remake, got {other:?}"),
    }
    assert!(a.f.git.read_ref(&try_ref(1)).unwrap().is_some());
    assert_eq!(a.f.git.read_ref(&try_ref(2)).unwrap(), None);
    assert_eq!(run(&a.local(2), &["ls-files", "--stage", "-z"]), before);
    release_lock(&held).unwrap();
}
