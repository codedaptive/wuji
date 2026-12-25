// codechi:test rit

use super::caller::caller;
use super::restore_support::{Scenario, ACTOR, REQUEST};
use crate::support::with_store;
use gitio::Git;
use oplog_files::KillPidProbe;
use wuji_api::PidProbe;
use std::{fs, os::unix::process::ExitStatusExt, path::PathBuf};
use testkit::{
    path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint,
};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{JoinRunError, Oid, OpPhase};

#[test]
fn restore_after_killed_resolve_and_real_undo_overwrites_only_that_resolves_finished_state() {
    let r = Scenario::paused();
    let paused = r.state_bytes();
    let shim = r.common().join("restore-kill-git");
    fs::create_dir_all(&shim).unwrap();
    write_git_path_kill_shim(&shim, 1, KillPoint::After).unwrap();
    let pid_file = r.common().join("restore-worker.pid");
    let mut command = test_child("join_restore::restore_crash::resolve_worker").unwrap();
    command
        .env("PATH", path_with_first(&shim))
        .env("RESTORE_RIT_REPO", &r.f.repo.path)
        .env("RESTORE_RIT_TREE", r.caller_tree.as_str())
        .env("RESTORE_RIT_PID", &pid_file);
    let output = run_with_kill_gate(&mut command, &r.common()).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{output:?}");
    let pid: u32 = fs::read_to_string(pid_file).unwrap().parse().unwrap();
    assert_eq!(
        KillPidProbe.pid_state(pid),
        wuji_types::PidState::Dead,
        "actual worker reaped before releasing its git wrapper"
    );
    let leftover = r.state_bytes();
    assert_ne!(
        leftover, paused,
        "kill must leave the resolve's saved final fields, not the original pause"
    );
    let to = r.f.git.read_ref(REQUEST).unwrap().unwrap();
    assert_ne!(to, r.tip);
    let text = std::str::from_utf8(&leftover).unwrap();
    assert!(text.contains(&format!("\"rebased_to\":\"{to}\"")));
    assert!(text.contains(&format!("\"folder_tree\":\"{}\"", r.folder_tree)));
    let log = with_store(&r.common(), |store| oplog::read_valued_log_in(store)).unwrap();
    assert_eq!(
        log.records.len(),
        1,
        "the killed transaction has an intent but no done record yet"
    );
    assert_eq!(log.records[0].record.phase, OpPhase::Intent);
    r.call(|_log| Ok(())).unwrap();
    let op = r.done();
    r.assert_values(&op, &paused);
    r.undo(&op);
    assert_eq!(
        r.state_bytes(),
        leftover,
        "oplog undo moves refs, not Join's state file"
    );
    let before = r.observe();
    assert_eq!(r.restore(&op).unwrap(), r.restored(false));
    assert_eq!(
        r.state_bytes(),
        paused,
        "overwrite only the undone resolve's own saved final state"
    );
    assert_eq!(r.observe(), before);
    let again = r.assert_rebased(r.resolve().unwrap());
    assert_eq!(
        r.f.git.commit_info(&again).unwrap(),
        r.f.git.commit_info(&to).unwrap()
    );
    r.assert_git_committer(&again);
    r.assert_git_committer(&to);
    let records = with_store(&r.common(), |store| oplog::read_op_log_in(store)).unwrap().records;
    let phases: Vec<_> = records.iter().map(|v| (v.kind.as_str(), v.phase)).collect();
    assert_eq!(
        phases,
        vec![
            ("join-rebase", OpPhase::Intent),
            ("lock-takeover", OpPhase::Intent),
            ("lock-takeover", OpPhase::Done),
            ("lock-takeover", OpPhase::Intent),
            ("lock-takeover", OpPhase::Done),
            ("join-rebase", OpPhase::Done),
            ("undo", OpPhase::Intent),
            ("undo", OpPhase::Done),
            ("join-rebase", OpPhase::Intent),
            ("join-rebase", OpPhase::Done),
        ]
    );
    for (i, lock) in [(1, "oplog.lock"), (3, "join-restore-rit.lock")] {
        let key = &records[i].key;
        assert!(
            key.starts_with("lock-takeover:") && key.contains(&format!("wuji/locks/{lock}:{pid}@")),
            "{key}"
        );
    }
}

#[test]
#[ignore = "actual SIGKILL resolve worker, invoked and reaped by the restore crash parent"]
fn resolve_worker() {
    let path = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let repo = path("RESTORE_RIT_REPO");
    fs::write(path("RESTORE_RIT_PID"), std::process::id().to_string()).unwrap();
    let git = Git::new(&repo);
    let tree = Oid::parse(&std::env::var("RESTORE_RIT_TREE").unwrap()).unwrap();
    let result: Result<_, JoinRunError> = caller(&git, &repo, |_log| {
        join::resolve_on_base_settling(
            &git,
            _log,
            &wuji_system::System,
            &repo,
            &tree,
            ACTOR,
            &wuji_types::Receipts(&|_| false),
        )
        .map(|settled| settled.answer.0)
    });
    panic!("resolve worker must be killed at the real ref transaction, not return {result:?}");
}
