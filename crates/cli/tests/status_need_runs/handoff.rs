// codechi:test rit
use crate::{observe::*, support::*};
use testkit::raw_git;
#[cfg(unix)]
use wuji_api::GitObjects;
use wuji_api::{GitFolder, GitRepo};
use wuji_types::IndexTreeError;
// A signal: only the test that SIGKILLs ccwuji at testkit's #!/bin/sh git shim uses these.
#[cfg(unix)]
use {oplog_files::KillPidProbe, wuji_api::PidProbe, std::{fs, os::unix::process::ExitStatusExt}, testkit::KillPoint, wuji_types::OpPhase};

#[cfg(unix)]
#[test]
fn status_reads_a_reaped_join_killed_after_done_without_recovering_or_moving_the_folder() {
    let f = Fixture::new(); let old = f.save_topic(); let zone = f.advance_zone(false);
    let old_index = raw(&f.local(), &["ls-files", "--stage", "-z"]);
    let old_tree = f.git.commit_info(&old).unwrap().tree;
    let dir = f.common.join("status-kill-git"); fs::create_dir(&dir).unwrap();
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog_files::oplog_path(&f.common),
        r#""kind":"join-rebase".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut command = f.command(&f.request, &["--json", "join"]);
    command.env("PATH", testkit::path_with_first(&dir));
    let killed = testkit::run_with_kill_gate(&mut command, &f.common).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    let holder = fs::read(f.lock_path()).unwrap();
    let pid = oplog::decode_lock_record(std::str::from_utf8(&holder).unwrap()).unwrap().pid;
    assert_eq!(KillPidProbe.pid_state(pid), wuji_types::PidState::Dead, "shared gate acknowledged kernel reaping before wrapper release");
    let new = f.head(); assert_ne!(new, old);
    assert_eq!(f.git.commit_info(&new).unwrap().parents, vec![zone]);
    assert_eq!(raw(&f.local(), &["ls-files", "--stage", "-z"]), old_index);
    assert_eq!(f.local().index_tree(&f.request).unwrap(), old_tree);
    assert!(!f.request.join("src/upstream").exists());
    let records = f.records(); let rebase: Vec<_> = records.iter().filter(|r| r.kind == "join-rebase").collect();
    assert_eq!(rebase.len(), 2); assert_eq!(rebase[0].phase, OpPhase::Intent); assert_eq!(rebase[1].phase, OpPhase::Done);
    assert_eq!(rebase[0].op_id, rebase[1].op_id);
    let report = status(&f, "stalled");
    assert_eq!(report.text("stalled_from"), old.as_str()); assert_eq!(report.text("stalled_to"), new.as_str());
    assert_eq!(report.text("next"), "ccwuji join"); assert_eq!(fs::read(f.lock_path()).unwrap(), holder, "status ran no recover");
    f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(f.head(), new); assert!(!f.lock_path().exists());
    assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"upstream work\n");
    let finished = status(&f, "joined");
    assert!(finished.is_null("stalled_from")); assert!(finished.is_null("stalled_to"));
    assert_eq!(finished.text("next"), "nothing to do: the request is on the zone");
    assert_eq!(f.records().iter().filter(|r| r.kind == "join-rebase" && r.phase == OpPhase::Done).count(), 1);
}

#[test]
fn status_unmerged_real_index_is_conflicted_not_a_stalled_move() {
    // Status first exposes a real stall; actual Gitio index_tree must then classify copied unmerged entries.
    let f = Fixture::new(); let (old, new, _) = f.pending_rebase();
    let pending = status(&f, "stalled");
    assert_eq!(pending.text("stalled_from"), old.as_str()); assert_eq!(pending.text("stalled_to"), new.as_str());
    let mut ids = Vec::new();
    for bytes in [b"base\n".as_slice(), b"ours\n", b"theirs\n"] {
        ids.push(oid(&raw_git(f.git.repo(), &["hash-object", "-w", "--stdin"], &stdin(bytes)).stdout));
    }
    let input = format!("0 {}\tsrc/file\n100644 {} 1\tsrc/file\n100644 {} 2\tsrc/file\n100644 {} 3\tsrc/file\n",
        "0".repeat(40), ids[0], ids[1], ids[2]);
    raw_git(&f.request, &["update-index", "--index-info"], &stdin(input.as_bytes()));
    assert!(matches!(f.local().index_tree(&f.request), Err(IndexTreeError::Unmerged { paths })
        if paths == vec![std::path::PathBuf::from("src/file")]));
    f.write("src/file", b"unmerged local work differs from the last snapshot\n");
    let report = status(&f, "unsaved");
    assert_eq!(report.strings("conflicted"), &["src/file"]);
    assert!(report.is_null("stalled_from")); assert!(report.is_null("stalled_to"));
    assert_eq!(report.text("next"), "ccwuji save \"<sentence>\"");
}
