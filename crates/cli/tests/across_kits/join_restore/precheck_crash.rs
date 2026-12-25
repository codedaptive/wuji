// codechi:test rit
use super::restore_support::{Scenario, REQUEST};
use crate::support::with_store;
use oplog_files::KillPidProbe;
use wuji_api::PidProbe;
use std::{fs, os::unix::process::ExitStatusExt};
use testkit::{
    path_with_first, run_with_kill_gate, test_child, write_git_path_kill_shim, KillPoint,
};
use wuji_api::{GitObjects, GitRefs};
use wuji_types::OpPhase;

#[test]
fn precheck_of_a_killed_resolves_own_finished_state_is_ok_then_undo_and_restore_succeed() {
    let r = Scenario::paused();
    let paused = r.state_bytes();
    let shim = r.common().join("precheck-kill-git");
    fs::create_dir_all(&shim).unwrap();
    write_git_path_kill_shim(&shim, 1, KillPoint::After).unwrap();
    let pid_file = r.common().join("precheck-worker.pid");
    let mut command = test_child("join_restore::restore_crash::resolve_worker").unwrap();
    command
        .env("PATH", path_with_first(&shim))
        .env("RESTORE_RIT_REPO", &r.f.repo.path)
        .env("RESTORE_RIT_TREE", r.caller_tree.as_str())
        .env("RESTORE_RIT_PID", &pid_file);
    let output = run_with_kill_gate(&mut command, &r.common()).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{output:?}");
    let pid: u32 = fs::read_to_string(pid_file).unwrap().parse().unwrap();
    assert_eq!(KillPidProbe.pid_state(pid), wuji_types::PidState::Dead);
    let leftover = r.state_bytes();
    let to = r.f.git.read_ref(REQUEST).unwrap().unwrap();
    assert_ne!(leftover, paused);
    assert_ne!(to, r.tip);
    let text = std::str::from_utf8(&leftover).unwrap();
    assert!(text.contains(&format!("\"rebased_to\":\"{to}\"")));
    assert!(text.contains(&format!("\"folder_tree\":\"{}\"", r.folder_tree)));
    let log = with_store(&r.common(), |store| oplog::read_valued_log_in(store)).unwrap();
    assert_eq!(log.records.len(), 1);
    assert_eq!(log.records[0].record.phase, OpPhase::Intent);
    r.call(|_log| Ok(())).unwrap();
    let op = r.done();
    r.assert_values(&op, &paused);
    let before = r.observe();
    r.call(|_log| {
        join::check_restore_join_state(&r.f.git, &wuji_system::System, &r.f.repo.path, &op)
    })
    .unwrap();
    assert_eq!(r.state_bytes(), leftover);
    assert_eq!(r.observe(), before);
    r.undo(&op);
    assert_eq!(r.state_bytes(), leftover);
    let before = r.observe();
    assert_eq!(r.restore(&op).unwrap(), r.restored(false));
    assert_eq!(r.state_bytes(), paused);
    assert_eq!(r.observe(), before);
    let again = r.assert_rebased(r.resolve().unwrap());
    assert_eq!(
        r.f.git.commit_info(&again).unwrap(),
        r.f.git.commit_info(&to).unwrap()
    );
    r.assert_git_committer(&again);
    r.assert_git_committer(&to);
}
