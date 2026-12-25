// codechi:test rit
use crate::support::with_land_log;
use wuji_system::System;
use crate::land_restore::{owed_ops::refs, push_fixture::{with_lock, Prepared, ACTOR, ANSWER}, support::REQUIRE_NONE};
use gitio::Git;
use wuji_api::LogOps;
use wuji_types::LockName;
use std::{fs, os::unix::process::ExitStatusExt, path::PathBuf};
use testkit::KillPoint;
use wuji_api::GitRepo;

pub fn interrupt(p: &Prepared, point: KillPoint) {
    let shim = p.kill_shim(); fs::create_dir(&shim).unwrap();
    testkit::write_git_path_verb_kill_shim(&shim, "push", 1, point).unwrap();
    let output = testkit::run_with_kill_gate(&mut p.child("land_restore::push_kill::rit_remote_push_worker", &shim), p.f.git.repo()).unwrap();
    assert_eq!(output.status.signal(), Some(9), "actual publish worker must be killed: {output:?}");
    assert_eq!(p.push_count(), 1);
}

fn worker_git() -> (Git, PathBuf) {
    (Git::new(std::env::var_os("RIT_REPO").unwrap()), std::env::var_os("RIT_COMMON").unwrap().into())
}

#[test]
#[ignore = "subprocess entry only; parents select it with Testkit and verify its SIGKILL/reap"]
fn rit_remote_push_worker() {
    let (git, common) = worker_git();
    let answer = oplog::Log::new(&git, oplog_files::Files::at(&common).store()).with_lock(&LockName::Land, "rit3-killed-worker", || {
        crate::support::with_op_log(&git, &common, |log| log.recover()).unwrap();
        with_land_log(&git, |log| land::publish_with_push_judged_recorded(&git, log, None::<(&gitio::Git, &oplog::Log<'_, gitio::Git>)>, &System, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE)))
    });
    panic!("the selected push boundary must kill this worker before publish returns: {answer:?}");
}

#[test]
#[ignore = "subprocess entry only; Prepared::publish_in_child runs it and reads its answer line"]
fn rit_publish_worker() {
    let (git, common) = worker_git();
    let answer = oplog::Log::new(&git, oplog_files::Files::at(&common).store()).with_lock(&LockName::Land, "rit3-publish-worker", || {
        crate::support::with_op_log(&git, &common, |log| log.recover()).unwrap();
        Ok::<_, wuji_types::OplogError>(with_land_log(&git, |log| land::publish_with_push_judged_recorded(&git, log, None::<(&gitio::Git, &oplog::Log<'_, gitio::Git>)>, &System, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE))))
    }).unwrap();
    println!("\n{ANSWER}{answer:?}");
}

#[test]
#[ignore = "subprocess entry only; recover_leaves_open runs it with a git that fails every call"]
fn rit_recover_worker() {
    let (git, common) = worker_git();
    oplog::Log::new(&git, oplog_files::Files::at(&common).store()).with_lock(&LockName::Land, "rit3-recover-worker", || {
        assert_eq!(crate::support::with_op_log(&git, &common, |log| log.recover()).unwrap(), vec![]);
        assert_eq!(crate::support::with_op_log(&git, &common, |log| log.recover()).unwrap(), vec![]);
        Ok::<_, wuji_types::OplogError>(())
    }).unwrap();
}

pub fn recover_leaves_open(p: &Prepared) {
    with_lock(p, || Ok::<_, wuji_types::OplogError>(()));
    let path = p.f.common.join("wuji").join("oplog.jsonl");
    let before = fs::read(&path).unwrap();
    let no_git = p.f.git.repo().join("rit3-no-git");
    let called = p.f.git.repo().join("rit3-recovery-called");
    fs::create_dir_all(&no_git).unwrap();
    testkit::write_git_path_shim(&no_git, b"printf 'called\\n' >> \"$RIT_RECOVERY_CALLED\"\nexit 1\n").unwrap();
    let output = p.child("land_restore::push_kill::rit_recover_worker", &no_git).env("RIT_RECOVERY_CALLED", &called).output().unwrap();
    assert!(output.status.success(), "recovery worker failed: {output:?}");
    assert!(!called.exists(), "local recovery must not even invoke Git for this marked remote intent");
    assert_eq!(fs::read(&path).unwrap(), before, "local recovery must not close/rewrite the marked push");
    let plain = oplog::read_op_log_in(oplog_files::Files::at(&p.f.common).store()).unwrap().records;
    assert_eq!(wuji_types::open_intents(&plain), vec![&p.pushes()[0].record]);
    let marked = oplog::read_marked_log_in(oplog_files::Files::at(&p.f.common).store()).unwrap().records;
    let valued = oplog::read_valued_log_in(oplog_files::Files::at(&p.f.common).store()).unwrap().records;
    assert_eq!(plain, marked.iter().map(|m| m.record.clone()).collect::<Vec<_>>());
    assert_eq!(valued.iter().map(|v| v.record.clone()).collect::<Vec<_>>(), plain);
    assert!(marked.iter().zip(&valued).all(|(m, v)| m.values == v.values));
}
