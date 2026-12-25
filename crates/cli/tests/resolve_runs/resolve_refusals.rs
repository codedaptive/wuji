// codechi:test rit
use wuji_system::System;
use crate::{json::check, paused::Paused, support::*};
use wuji_api::{GitRefs, GitRepo, LogOps};
use wuji_types::{LockName, LockRecord};
use std::fs;
use std::time::Duration;

#[test]
fn resolve_live_join_lock_is_exit_three_with_exact_holder_and_no_snapshot_or_state_changes() {
    let r = Paused::new(false); let f = &r.f; f.write("sub/keep", b"must not be snapshotted\n");
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "resolve-live-holder".into(), since: 321 };
    crate::support::join_wait(&f.common, 0);
    let files = oplog_files::Files::at(&f.common);
    let held = oplog::acquire_lock_in(files.store(), &LockName::Join("core".into()), &holder).unwrap();
    let bytes = fs::read(f.lock_path()).unwrap(); let before = f.observe(); let state = r.state_bytes();
    let report = f.report(&["--json", "resolve"], "resolve", 4, "busy");
    assert_eq!(report.number("holder_pid"), u64::from(holder.pid)); assert_eq!(report.text("holder_host"), holder.host);
    assert_eq!(report.text("holder_key"), "resolve-live-holder"); assert_eq!(report.number("since"), 321);
    assert!(report.lines().contains("nothing ran")); assert_eq!(f.observe(), before); assert_eq!(r.state_bytes(), state);
    assert_eq!(fs::read(f.lock_path()).unwrap(), bytes);
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"must not be snapshotted\n");
    oplog::release_lock_in(oplog_files::Files::of_lock(&held.path).store(), &held).unwrap(); r.assert_unmoved();
}

#[test]
fn unborn_head_resolve_is_refused_without_moving_any_refs() {
    let f = Fixture::new();
    let request = f.git.read_ref(REQUEST).unwrap();
    let zone = f.git.read_ref(ZONE).unwrap();
    let snapshot = f.git.read_ref(SNAP).unwrap();
    raw(&f.local(), &["checkout", "--orphan", "unborn-test"]);
    f.write("src/file", b"unsaved unborn work\n");

    let report = f.report(&["--json", "resolve"], "resolve", 3, "refused");
    assert_eq!(report.text("owner"), "the folder's HEAD");
    assert_eq!(report.text("next"), "check out the request's branch in the folder, then repeat the same command");
    assert_eq!(report.strings("lines"), &[
        format!("HEAD of the folder {} has no commit", f.request.display()),
    ]);
    assert_eq!(f.git.read_ref("refs/heads/unborn-test").unwrap(), None);
    assert_eq!(f.git.read_ref(REQUEST).unwrap(), request);
    assert_eq!(f.git.read_ref(ZONE).unwrap(), zone);
    assert_eq!(f.git.read_ref(SNAP).unwrap(), snapshot);
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"unsaved unborn work\n");
    assert!(!f.lock_path().exists());
}

#[test]
fn resolve_argument_is_exit_four_with_full_usage_and_no_lock_or_work() {
    let r = Paused::new(false); let f = &r.f; let before = f.observe(); let state = r.state_bytes();
    let report = f.report(&["--json", "resolve", "unexpected"], "resolve", 2, "usage");
    assert!(report.lines().contains("resolve takes no arguments"));
    assert_eq!(
        report.text("next"),
        "ccwuji resolve ([--key <operation key>] [--json] | --actor <name> [--key <operation key>] [--json])"
    );
    assert_eq!(f.observe(), before); assert_eq!(r.state_bytes(), state); r.assert_unmoved();
}

#[test]
fn real_attempt_folders_refuse_join_and_resolve_before_held_lock_recovery_or_snapshot() {
    let f = Fixture::new(); f.save_topic(); let attempts = f.root.join("attempts");
    let files = oplog_files::Files::at(&f.common);
    let log = oplog::Log::new(&f.git, files.store());
    log.recover().unwrap();
    folders::make_attempts_waiting(&setup(&f.git, &attempts), &log, "core", "task", &["src".into(), "sub".into()], 2,
        wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "must-not-inspect-lock".into(), since: 456 };
    let held = oplog::acquire_lock_in(files.store(), &LockName::Join("core".into()), &holder).unwrap();
    let lock = fs::read(f.lock_path()).unwrap();
    for k in [1, 2] {
        let path = attempts.join(format!("try-{k}")); write(&path, "src/file", b"unsaved attempt work\n");
        let local = gitio::Git::new(path.clone()); let dir = local.git_dir(&path).unwrap();
        let record = fs::read(dir.join("wuji-folder.json")).unwrap();
        let state = dir.join("wuji-join.json"); fs::write(&state, b"not a paused join\n").unwrap();
        let index = raw(&local, &["ls-files", "--stage", "-z"]); let before = f.observe();
        assert_eq!(folders::make::read_folder_record(&System, &dir).unwrap().unwrap().kind, wuji_types::FolderKind::Attempt(k));
        for verb in ["join", "resolve"] {
            let report = check(f.command(&path.join("src"), &["--json", verb]).output().unwrap(), verb, 3, "refused");
            assert_eq!(report.text("owner"), "this request");
            assert!(report.lines().contains(&format!("this is attempt folder {k} of request task: ccwuji {verb} runs in the request's own folder")));
            assert!(report.lines().contains("nothing ran"));
            assert_eq!(report.text("next"), "keep or drop the attempts, then ccwuji join in the request's folder");
            assert_eq!(f.observe(), before); assert_eq!(raw(&local, &["ls-files", "--stage", "-z"]), index);
            assert_eq!(fs::read(path.join("src/file")).unwrap(), b"unsaved attempt work\n");
            assert_eq!(fs::read(&state).unwrap(), b"not a paused join\n"); assert_eq!(fs::read(dir.join("wuji-folder.json")).unwrap(), record);
            assert_eq!(fs::read(f.lock_path()).unwrap(), lock);
            assert!(f.git.read_ref(&format!("{}core/task/{k}", wuji_types::TRYSNAP_REF_PREFIX)).unwrap().is_none());
        }
    }
    oplog::release_lock_in(oplog_files::Files::of_lock(&held.path).store(), &held).unwrap(); assert!(!f.lock_path().exists());
}

