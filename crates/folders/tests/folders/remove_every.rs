// codechi:test rit
//! Real ordered teardown, refusal and crash recovery for remove_every_folder.
use super::attempt_support::worktrees;
use super::every_support::Every;
use super::maintenance_support::{caller, records, refs, ACTOR};
use super::set_aside_support::{set_aside_files, siblings};
use folders::{FolderError, Removed};
use oplog::{OpPhase, OpResult};
use std::fs;

#[test]
fn remove_every_orders_folders_preserves_refs_and_finishes_set_aside() {
    let e = Every::new(2);
    e.a.trysnaps(2);
    crate::support::run(&e.a.f.git, &["update-ref", "refs/wuji/snap/red/one", e.a.f.head.as_str()]);
    let paths = e.paths();
    #[cfg(unix)]
    let volume = {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(&paths[1]).unwrap().dev()
    };
    fs::remove_dir_all(&paths[1]).unwrap();
    let before_refs = refs(&e.a.f.git);
    let start = records(&e.a.f).len();
    let (removed, aside) = caller(&e.a.f.git, &e.a.f.common, || folders::remove_every_folder(&e.a.f.git, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap();
    assert_eq!(removed.iter().map(|(path, _)| path).collect::<Vec<_>>(), paths.iter().collect::<Vec<_>>());
    assert!(matches!(removed[0].1, Removed::Present { kept: None }));
    assert!(matches!(removed[1].1, Removed::Gone { kept: None, .. }));
    #[cfg(unix)]
    if let Removed::Gone { evidence, .. } = &removed[1].1 {
        assert_eq!(evidence.record_volume, volume);
        assert_eq!(evidence.ancestor_volume, volume);
        assert_eq!(fs::canonicalize(&evidence.ancestor).unwrap(), fs::canonicalize(paths[1].parent().unwrap()).unwrap());
    }
    assert!(matches!(removed[2].1, Removed::Present { kept: None }));
    assert!(matches!(removed[3].1, Removed::Present { kept: None }));
    assert_eq!(aside.len(), 3);
    assert!(paths.iter().all(|path| !path.exists()));
    assert!(worktrees(&e.a.f.git).iter().all(|(path, _)| !paths.contains(path)));
    assert_eq!(refs(&e.a.f.git), before_refs);
    let log = records(&e.a.f);
    let added = &log[start..];
    assert_eq!(added.len(), 8);
    for pair in added.chunks_exact(2) {
        assert_eq!(pair[0].phase, OpPhase::Intent);
        assert_eq!(pair[1].phase, OpPhase::Done);
        assert_eq!(pair[1].result, Some(OpResult::Moved));
        assert_eq!(pair[0].op_id, pair[1].op_id);
        for record in pair {
            assert_eq!(record.kind, "folder-remove");
            assert!(record.key.starts_with("folders:remove-every:"));
            assert!(record.moves.is_empty());
        }
    }
    assert!(folders::finish_set_aside(&aside).is_empty());
    for item in &aside { assert!(!item.path.exists()); assert!(!item.file.exists()); }
    assert!(set_aside_files(&e.a.f.common).is_empty());
    for path in &paths { assert!(siblings(path).is_empty()); }
}

#[test]
fn remove_every_refusal_names_request_and_keeps_later_folders() {
    let e = Every::new(2);
    e.a.trysnaps(2);
    let paths = e.paths();
    let before_refs = refs(&e.a.f.git);
    fs::create_dir(e.a.f.git.git_dir(&e.a.request).unwrap().join("modules")).unwrap();
    let error = caller(&e.a.f.git, &e.a.f.common, || folders::remove_every_folder(&e.a.f.git, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap_err();
    let FolderError::Git(error) = error else { panic!("expected git refusal: {error:?}") };
    assert!(error.args.iter().any(|arg| arg == &e.a.request.to_string_lossy()), "{error:?}");
    let listed = worktrees(&e.a.f.git);
    for path in &paths[..2] { assert!(!path.exists()); assert!(!listed.iter().any(|(p, _)| p == path)); }
    for path in &paths[2..] { assert!(path.is_dir()); assert!(listed.iter().any(|(p, _)| p == path)); }
    let mut aside = std::collections::BTreeSet::new();
    for path in &paths[..2] {
        let found = siblings(path);
        assert_eq!(found.len(), 1);
        aside.insert(found[0].clone());
    }
    assert_eq!(aside.len(), 2);
    assert_eq!(set_aside_files(&e.a.f.common).len(), 2);
    assert!(siblings(&e.a.request).is_empty());
    let swept = folders::sweep_set_aside(&e.a.f.common);
    assert_eq!(swept.deleted.into_iter().collect::<std::collections::BTreeSet<_>>(), aside);
    assert!(swept.left.is_empty());
    for path in &paths { assert!(siblings(path).is_empty()); }
    assert!(set_aside_files(&e.a.f.common).is_empty());
    for path in &paths[2..] { assert!(path.is_dir()); assert!(worktrees(&e.a.f.git).iter().any(|(p, _)| p == path)); }
    assert_eq!(refs(&e.a.f.git), before_refs);
}

#[cfg(unix)]
#[test]
fn remove_every_unreachable_is_preflighted_before_any_removal() {
    use super::maintenance_support::edit_volume;
    use std::os::unix::fs::MetadataExt;
    let e = Every::new(2);
    let volume = fs::metadata(&e.zone).unwrap().dev();
    edit_volume(&e.a.f.git.git_dir(&e.zone).unwrap().join("wuji-folder.json"), volume, Some(volume.checked_add(1).unwrap()));
    fs::remove_dir_all(&e.zone).unwrap();
    let before = e.a.state();
    let error = caller(&e.a.f.git, &e.a.f.common, || folders::remove_every_folder(&e.a.f.git, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap_err();
    assert!(matches!(error, FolderError::FolderUnreachable { path, why } if path == e.zone && !why.is_empty()));
    assert_eq!(e.a.state(), before);
    for path in &e.paths()[..3] { assert!(path.is_dir()); }
}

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
    let (_, aside) = caller(&e.a.f.git, &e.a.f.common, || folders::remove_every_folder(&e.a.f.git, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap();
    assert!(folders::finish_set_aside(&aside).is_empty());
    assert!(oplog::open_intent(&e.a.f.common, &intent.op_id).unwrap().is_none());
    assert!(paths.iter().all(|path| !path.exists()));
    assert!(worktrees(&e.a.f.git).iter().all(|(path, _)| !paths.contains(path)));
    assert_eq!(refs(&e.a.f.git), before_refs);
    let swept = folders::sweep_set_aside(&e.a.f.common);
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
    caller(&git, &common, || folders::remove_every_folder(&git, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap();
    panic!("worker must be killed during worktree removal");
}
