// codechi:test rit
//! move_folder_with_receipts's refusals, moves and repeats, including a crash inside the folder-move op's step.
//! Joins folders::move_folder_with_receipts -> gitio::folder_move_with_receipts -> real sparse index/files and oplog::apply_protected_with_step.
use super::move_support::{assert_move_op, assert_step_refused, MoveFixture, BRANCH};
use crate::support::{run, write};
use folders::FolderError;
use oplog::{read_op_log, HeldLockError};
use std::{fs, path::PathBuf};

// Unix only: SIGKILL of the worker and run_with_kill_gate's mkfifo gate.
#[cfg(unix)]
/// The crash test's shim body: runs the real move (`read-tree -m -u` without `-n` or `--no-sparse-checkout`), then
/// kills its parent, the worker, and holds run_with_kill_gate's gate until the worker is reaped. Every other git call
/// execs real git. Flags are matched with has_arg because git_word skips flags after the verb.
const KILL_AFTER_REAL_MOVE: &[u8] = br#"worker=$PPID
if [ "$(git_word 1 "$@")" = read-tree ] && has_arg -m "$@" && has_arg -u "$@" \
  && ! has_arg -n "$@" && ! has_arg --no-sparse-checkout "$@"; then
  "$real_git" "$@"
  printf 'armed\n' > "$TESTKIT_GATE_ARMED"
  kill -KILL "$worker"
  # Keep our output pipes open until the outer test has observed and reaped worker death.
  IFS= read -r release < "$TESTKIT_GATE_RELEASE"
  [ "$release" = release ] || exit 97
  # A live worker or zombie still has a pid; only parent reaping removes it.
  if kill -0 "$worker" 2>/dev/null; then
    printf 'not-reaped\n' > "$TESTKIT_GATE_ACK"
  else
    printf 'reaped\n' > "$TESTKIT_GATE_ACK"
  fi
  exit 0
fi
exec "$real_git" "$@"
"#;

#[test]
fn unsaved_folder_is_refused_with_save_next_step_and_no_ref_index_file_or_log_change() {
    // Public move_folder_with_receipts -> typed saved=false refusal before gitio, under the real caller lock.
    let m = MoveFixture::new();
    write(&m.folder, "kit/zone/file", b"actual unsaved local work\n");
    let before = m.observe();
    let raw_index = fs::read(m.git_dir.join("index")).unwrap();
    let error = m.move_saved(false).unwrap_err();
    let HeldLockError::Work(error) = error else { panic!("expected work refusal: {error:?}") };
    let text = error.to_string();
    assert!(text.contains("ccwuji save"), "{text}");
    assert!(matches!(error, FolderError::NotSaved { path } if path == m.folder));
    assert_eq!(m.observe(), before);
    assert_eq!(fs::read(m.git_dir.join("index")).unwrap(), raw_index);
}

#[test]
fn branch_already_at_new_gets_its_stale_files_and_index_moved_without_another_operation() {
    // The caller already moved the real branch; folders only catches up index/files.
    let m = MoveFixture::new();
    run(&m.f.git, &["update-ref", BRANCH, m.new.as_str(), m.f.head.as_str()]);
    assert_eq!(run(&m.local, &["write-tree"]), run(&m.f.git, &["rev-parse", &format!("{}^{{tree}}", m.f.head)]));
    assert_eq!(fs::read(m.folder.join("kit/zone/file")).unwrap(), b"zone\n");
    let refs = m.refs();
    let log = m.log();
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), refs);
    assert_eq!(m.log(), log);
    assert_eq!(fs::read(m.git_dir.join("wuji-folder.json")).unwrap(), record);
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), refs);
    assert_eq!(m.log(), log);
}

#[test]
fn branch_at_old_moves_only_the_request_branch_with_one_exact_folder_move_operation_and_repeat_is_inert() {
    // Public move_folder_with_receipts -> real read-tree -> oplog Intent/Done/CAS, preserving unrelated refs and folder record.
    let m = MoveFixture::new();
    let before_records = read_op_log(&m.f.common).unwrap().records.len();
    let mut expected_refs = m.refs();
    expected_refs.insert(BRANCH.into(), m.new.to_string());
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), expected_refs);
    assert_eq!(fs::read(m.git_dir.join("wuji-folder.json")).unwrap(), record);
    let records = read_op_log(&m.f.common).unwrap().records;
    assert_move_op(&records[before_records..], &m.f.head, &m.new);
    let after = m.observe();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.observe(), after);
}

#[test]
fn local_obstructions_refuse_with_a_failed_step_op_and_leave_folder_and_branch_unchanged() {
    // Even when the caller passes saved=true, real gitio read-tree must refuse work it would overwrite.
    for obstruction in ["unstaged", "staged", "untracked"] {
        let m = MoveFixture::new();
        let blocked = if obstruction == "untracked" { "kit/zone/new" } else { "kit/zone/file" };
        write(&m.folder, blocked, b"must not be overwritten\n");
        if obstruction == "staged" { run(&m.local, &["add", "--", blocked]); }
        let prefix = match obstruction { "unstaged" => " M", "staged" => "M ", _ => "??" };
        assert_eq!(run(&m.local, &["status", "--porcelain", "--", blocked]), format!("{prefix} {blocked}\n").as_bytes(), "{obstruction} fixture precondition");
        let before = m.observe();
        let start = read_op_log(&m.f.common).unwrap().records.len();
        let error = m.move_saved(true).expect_err(&format!("real {obstruction} obstruction must refuse without overwriting {blocked}"));
        match error {
            HeldLockError::Work(FolderError::MoveRefused { path, paths }) => {
                assert_eq!(path, m.folder);
                assert_eq!(paths, vec![PathBuf::from(blocked)], "{obstruction}");
            }
            other => panic!("expected MoveRefused for {obstruction}: {other:?}"),
        }
        // Compare semantic index entries: gitio legitimately refreshes index stat/cache data before refusing.
        let mut after = m.observe();
        after.log = before.log.clone();
        assert_eq!(after, before, "{obstruction}");
        assert_step_refused(&read_op_log(&m.f.common).unwrap().records[start..], &m.f.head, &m.new,
            &format!("{} was not moved: local changes are in the way at {}; nothing changed", m.folder.display(), blocked));
        assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    }
}

#[test]
fn ignored_obstruction_is_replaced_by_the_target_blob_while_unrelated_ignored_work_survives() {
    // move_folder_with_receipts -> gitio protection skips ignored files, then real sparse move installs target.
    let m = MoveFixture::new();
    fs::write(m.f.common.join("info/exclude"), b"/kit/zone/new\n/local-ignored\n").unwrap();
    write(&m.folder, "kit/zone/new", b"ignored bytes may be replaced\n");
    write(&m.folder, "local-ignored", b"unrelated ignored bytes stay\n");
    assert_eq!(run(&m.local, &["check-ignore", "--", "kit/zone/new"]), b"kit/zone/new\n");
    assert!(run(&m.local, &["status", "--porcelain", "--", "kit/zone/new"]).is_empty());
    let start = read_op_log(&m.f.common).unwrap().records.len();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(fs::read(m.folder.join("kit/zone/new")).unwrap(), b"new path bytes\n");
    assert_eq!(fs::read(m.folder.join("local-ignored")).unwrap(), b"unrelated ignored bytes stay\n");
    assert_move_op(&read_op_log(&m.f.common).unwrap().records[start..], &m.f.head, &m.new);
    let after = m.observe();
    m.move_saved(true).unwrap();
    assert_eq!(m.observe(), after);
}

#[test]
fn tracked_local_edits_refuse_with_a_failed_step_op_and_leave_folder_and_branch_unchanged() {
    // A real gitio refusal closes the folder-move op as step-refused.
    // saved=true deliberately reaches gitio's protection, rather than the early NotSaved guard.
    for staged in [false, true] {
        let m = MoveFixture::new();
        let path = "kit/zone/file";
        let edit = b"tracked local edit must survive\n";
        write(&m.folder, path, edit);
        if staged { run(&m.local, &["add", "--", path]); }
        let status = if staged { "M  kit/zone/file\n" } else { " M kit/zone/file\n" };
        assert_eq!(run(&m.local, &["status", "--porcelain", "--", path]), status.as_bytes());
        assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
        let before = m.observe();
        let start = read_op_log(&m.f.common).unwrap().records.len();
        let error = m.move_saved(true).expect_err("a tracked edit in the move's way must refuse");
        match error {
            HeldLockError::Work(FolderError::MoveRefused { path: folder, paths }) => {
                assert_eq!(folder, m.folder);
                assert_eq!(paths, vec![PathBuf::from(path)], "staged={staged}");
            }
            other => panic!("expected MoveRefused for staged={staged}: {other:?}"),
        }
        // gitio may refresh index stat/cache bytes; compare entries and the other state apart from the new log records.
        let mut after = m.observe();
        after.log = before.log.clone();
        assert_eq!(after, before, "staged={staged}");
        assert_step_refused(&read_op_log(&m.f.common).unwrap().records[start..], &m.f.head, &m.new,
            &format!("{} was not moved: local changes are in the way at {}; nothing changed", m.folder.display(), path));
        assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
        assert_eq!(fs::read(m.folder.join(path)).unwrap(), edit);
    }
}

// Unix only: SIGKILL of the worker and run_with_kill_gate's mkfifo gate.
#[cfg(unix)]
#[test]
fn killed_inside_folder_move_step_recovers_open_intent_and_repeats_to_new() {
    use crate::support::shim_child;
    use oplog::{decode_lock_record, KillPidProbe, OpPhase, OpResult, PidProbe};
    use std::os::unix::process::ExitStatusExt;
    use testkit::run_with_kill_gate;
    // Real worker under its caller lock -> successful read-tree -> SIGKILL/reap -> caller takeover/recover/repeat.
    let m = MoveFixture::new();
    let before_records = read_op_log(&m.f.common).unwrap().records.len();
    let mut expected_refs = m.refs();
    expected_refs.insert(BRANCH.into(), m.new.to_string());
    let shim_dir = m.f.common.join("folder-move-shim");
    // Shared run_with_kill_gate owns the FIFO/wait/reaped-ack protocol; the worker's Git finds the shim first on its
    // PATH. gitio::folder_move_with_receipts runs a `read-tree` to peel each of the old and new trees, then the dry run
    // `read-tree --no-sparse-checkout -n -m -u`, then the real move `read-tree -m -u`. The shim keys on the real
    // move's flags, not on how many read-trees come before it, and kills the worker after that call succeeds.
    let mut command = shim_child("moves::move_folder_crash_worker", &shim_dir, KILL_AFTER_REAL_MOVE);
    command.env("WUJI_TEST_MOVE_REPO", &m.f.repo.path)
        .env("WUJI_TEST_MOVE_FOLDER", &m.folder).env("WUJI_TEST_MOVE_COMMON", &m.f.common)
        .env("WUJI_TEST_MOVE_OLD", m.f.head.as_str()).env("WUJI_TEST_MOVE_NEW", m.new.as_str());
    let output = run_with_kill_gate(&mut command, &m.f.common).unwrap();
    assert_eq!(output.status.signal(), Some(9), "{output:?}");
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    assert_eq!(run(&m.local, &["write-tree"]), run(&m.f.git, &["rev-parse", &format!("{}^{{tree}}", m.new)]));
    assert_eq!(fs::read(m.folder.join("kit/zone/file")).unwrap(), b"moved new bytes\n");
    assert_eq!(fs::read(m.folder.join("kit/zone/new")).unwrap(), b"new path bytes\n");
    assert!(!m.folder.join("kit/zone/conflict").exists());
    let killed_records = read_op_log(&m.f.common).unwrap().records;
    let open = &killed_records[before_records..];
    assert_eq!(open.len(), 1, "the step was killed with one open intent");
    assert_eq!(open[0].kind, "folder-move");
    assert_eq!(open[0].phase, OpPhase::Intent);
    assert_eq!(open[0].result, None);
    let held = decode_lock_record(&fs::read_to_string(m.f.common.join("wuji/locks/join-red.lock")).unwrap()).unwrap();
    assert_eq!(held.key, "move-folder-caller");
    assert_eq!(KillPidProbe.pid_state(held.pid), oplog::PidState::Dead, "worker was actually reaped");
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.refs(), expected_refs);
    let records = read_op_log(&m.f.common).unwrap().records;
    let added = &records[before_records..];
    assert_eq!(added.len(), 8, "open intent, two lock takeovers, recovery and repeat");
    assert_eq!(added[0], open[0]);
    for pair in [&added[1..3], &added[3..5]] {
        assert_eq!(pair[0].kind, "lock-takeover");
        assert_eq!(pair[0].phase, OpPhase::Intent);
        assert_eq!(pair[1].kind, "lock-takeover");
        assert_eq!(pair[1].phase, OpPhase::Done);
        assert_eq!(pair[0].op_id, pair[1].op_id);
        assert_eq!(pair[1].result, Some(OpResult::Moved));
    }
    assert!(added[1].reason.contains("oplog"));
    assert!(added[3].reason.contains("join-red"));
    assert_eq!(added[5].kind, "folder-move");
    assert_eq!(added[5].op_id, open[0].op_id);
    assert_eq!(added[5].phase, OpPhase::Failed);
    assert_eq!(added[5].result, Some(OpResult::NotMoved { refs: vec![(BRANCH.into(), Some(m.f.head.clone()))] }));
    assert_move_op(&added[6..], &m.f.head, &m.new);
    let after = m.observe();
    m.move_saved(true).unwrap();
    m.assert_moved();
    assert_eq!(m.observe(), after);
}

// Unix only: SIGKILL of the worker and run_with_kill_gate's mkfifo gate.
#[cfg(unix)]
#[test]
#[ignore = "actual killed folder-move worker, invoked and reaped by the crash parent"]
fn move_folder_crash_worker() {
    use super::move_support::caller_move;
    use gitio::{Git, Oid};
    let path = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let git = Git::new(path("WUJI_TEST_MOVE_REPO"));
    let old = Oid::parse(&std::env::var("WUJI_TEST_MOVE_OLD").unwrap()).unwrap();
    let new = Oid::parse(&std::env::var("WUJI_TEST_MOVE_NEW").unwrap()).unwrap();
    caller_move(&git, &path("WUJI_TEST_MOVE_COMMON"), &path("WUJI_TEST_MOVE_FOLDER"), &old, &new, true).unwrap();
    panic!("real worker must be killed inside the folder-move step");
}
