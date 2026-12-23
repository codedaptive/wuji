// codechi:test rit
use crate::support::folder_log;
use wuji_system::System;
use super::attempt_support::worktrees;
use super::every_support::Every;
use super::maintenance_support::{caller, records, refs, ACTOR};
use super::set_aside_support::{set_aside_files, siblings};
use oplog::OpPhase;

#[cfg(unix)]
const KILL_AFTER_REMOVE: &[u8] = br#"worker=$PPID
if [ "$(git_word 1 "$@")" = worktree ] && [ "$(git_word 2 "$@")" = remove ]; then
  "$real_git" "$@" || exit $?
  printf 'armed\n' > "$TESTKIT_GATE_ARMED"
  kill -KILL "$worker"
  IFS= read -r release < "$TESTKIT_GATE_RELEASE"
  [ "$release" = release ] || exit 97
  if kill -0 "$worker" 2>/dev/null; then printf 'not-reaped\n' > "$TESTKIT_GATE_ACK"; else printf 'reaped\n' > "$TESTKIT_GATE_ACK"; fi
  exit 0
fi
exec "$real_git" "$@"
"#;

#[cfg(unix)]
#[test]
fn remove_every_recovers_after_real_worker_kill() {
    use std::os::unix::process::ExitStatusExt;
    let e = Every::new(2);
    e.a.trysnaps(2);
    let before_refs = refs(&e.a.f.git);
    let paths = e.paths();
    let start = records(&e.a.f).len();
    let mut command = crate::support::shim_child("remove_every::remove_every_crash_worker", &e.a.f.common.join("every-shim"), KILL_AFTER_REMOVE);
    command.env("WUJI_TEST_REPO", &e.a.f.repo.path).env("WUJI_TEST_COMMON", &e.a.f.common);
    let output = testkit::run_with_kill_gate(&mut command, &e.a.f.common).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{output:?}");
    let killed = records(&e.a.f);
    let intent = &killed[start];
    assert_eq!(intent.kind, "folder-remove");
    assert_eq!(intent.phase, OpPhase::Intent);
    assert!(intent.moves.is_empty());
    assert!(oplog::open_intent(&e.a.f.common, &intent.op_id).unwrap().is_some());
    let (_, aside) = caller(&e.a.f.git, &e.a.f.common, || folders::remove_every_folder(&e.a.f.git, folder_log!(e.a.f), &System, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    assert!(folders::finish_set_aside(&System, &aside).is_empty());
    assert!(oplog::open_intent(&e.a.f.common, &intent.op_id).unwrap().is_none());
    assert!(paths.iter().all(|path| !path.exists()));
    assert!(worktrees(&e.a.f.git).iter().all(|(path, _)| !paths.contains(path)));
    assert_eq!(refs(&e.a.f.git), before_refs);
    let files = oplog::Files::at(&e.a.f.common);
    let log = oplog::Log::new(&e.a.f.git, files.store());
    let swept = folders::sweep_set_aside(&e.a.f.git, &log, &System).unwrap();
    assert!(swept.left.is_empty());
    assert!(set_aside_files(&e.a.f.common).is_empty());
    for path in &paths { assert!(siblings(path).is_empty()); }
}

#[cfg(unix)]
#[test]
#[ignore = "worker invoked and killed by remove_every_recovers_after_real_worker_kill"]
fn remove_every_crash_worker() {
    let git = gitio::Git::new(std::env::var_os("WUJI_TEST_REPO").unwrap());
    let common = std::path::PathBuf::from(std::env::var_os("WUJI_TEST_COMMON").unwrap());
    caller(&git, &common, || folders::remove_every_folder(&git, folder_log!(&git, &common), &System, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    panic!("worker must be killed during worktree removal");
}
