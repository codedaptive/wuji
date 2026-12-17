use crate::support::*;
use crate::support::FormatterConfig;
use oplog::{KillPidProbe, PidProbe};
use std::{fs, os::unix::process::ExitStatusExt};
use testkit::KillPoint;

#[test]
fn configured_formatter_runs_once_before_save_or_join_and_its_bytes_enter_the_saved_commit() {
    for verb in ["save", "join"] {
        let f = Fixture::new(); let program = f.common.join("formatter.sh"); let trace = f.common.join("formatter.trace");
        script(&program, b"#!/bin/sh\nset -eu\ntrace=$1; shift\ntest \"$1\" = --; shift\nprintf 'run\\n' >>\"$trace\"\npwd >\"$trace.cwd\"\nprintf '%s\\0' \"$@\" >\"$trace.args\"\nfor path in \"$@\"; do printf 'formatted child output\\n' >\"$path\"; done\n");
        let mut config = f.init_args.clone(); config.formatter = Some(FormatterConfig { command: vec![program.to_str().unwrap().into(), trace.to_str().unwrap().into(), "--".into()], timeout_seconds: 60 }); f.configure(&config);
        f.write("src/file", b"unformatted input\n");
        let args = if verb == "save" { vec!["--json", "save", "Save formatted work"] } else { vec!["--json", "join"] };
        f.report(&args, verb, 0, if verb == "save" { "saved" } else { "joined" });
        assert_eq!(f.blob(&f.head(), "src/file"), b"formatted child output\n");
        assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"formatted child output\n");
        assert_eq!(fs::read(&trace).unwrap(), b"run\n");
        assert_eq!(fs::read(trace.with_extension("trace.args")).unwrap(), b"src/file\0");
        assert_eq!(fs::read_to_string(trace.with_extension("trace.cwd")).unwrap().trim_end(), f.request.to_str().unwrap());
        assert!(!f.lock_path().exists());
    }
}

#[test]
fn killed_cli_after_actual_rebase_transaction_recovers_then_moves_folder_before_save_once() {
    let f = Fixture::new(); let old = f.save_topic(); let zone = f.advance_zone(false);
    let dir = f.common.join("git-shim"); fs::create_dir(&dir).unwrap();
    // The topic is already saved, so the join's first ref update is its rebase transaction, `update-ref --stdin`,
    // written after the join-rebase intent; the shim runs it, then kills the join before it moves the folder.
    testkit::write_git_path_kill_shim(&dir, 1, KillPoint::After).unwrap();
    let mut command = f.command(&f.request, &["--json", "join"]);
    command.env("PATH", testkit::path_with_first(&dir));
    let killed = testkit::run_with_kill_gate(&mut command, &f.common).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    assert_eq!(fs::read_to_string(dir.join("git-path-kill-shim.count")).unwrap().lines().count(), 1);
    // The killed child still holds the join lock: its record names the pid, which the gate saw reaped.
    let holder = oplog::decode_lock_record(&fs::read_to_string(f.lock_path()).unwrap()).unwrap();
    assert_eq!(KillPidProbe.pid_state(holder.pid), oplog::PidState::Dead, "kernel wait/reap BEFORE releasing the git shim");
    let new = f.head(); assert_ne!(new, old); assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(zone.clone()));
    assert_eq!(f.git.commit_info(&new).unwrap().parents, vec![zone]);
    assert_eq!(f.blob(&new, "src/file"), b"topic work\n"); assert_eq!(f.blob(&new, "src/upstream"), b"upstream work\n");
    assert!(!f.request.join("src/upstream").exists(), "the app has not moved the folder yet");
    let records = f.records();
    let intent = records.iter().find(|r| r.kind == "join-rebase" && r.phase == oplog::OpPhase::Intent).unwrap();
    assert_eq!(oplog::open_intent(&f.common, &intent.op_id).unwrap(), Some(intent.moves.clone()));
    let report = f.report(&["--json", "join"], "join", 0, "joined");
    assert_eq!(report.text("finished_move_from"), old.as_str()); assert_eq!(report.text("finished_move_to"), new.as_str());
    assert!(!report.flag("saved_written"), "folder catch-up must happen BEFORE saving, not save the old folder as new work");
    assert_eq!(f.head(), new); assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"upstream work\n");
    assert_eq!(f.records().iter().filter(|r| r.kind == "join-rebase" && r.phase == oplog::OpPhase::Done).count(), 1);
    assert_eq!(oplog::open_intent(&f.common, &intent.op_id).unwrap(), None); assert!(!f.lock_path().exists());
    let before = f.observe(); f.report(&["--json", "join"], "join", 0, "joined"); assert_eq!(f.observe(), before);
}
