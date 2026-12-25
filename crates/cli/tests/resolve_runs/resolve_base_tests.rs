// codechi:test rit
use wuji_system::System;
use crate::{paused::Paused, support::{raw, REQUEST}};
use std::fs;
#[cfg(unix)]
use wuji_api::GitObjects;
use wuji_api::GitRepo;
// A signal: only the test that SIGKILLs ccwuji at testkit's #!/bin/sh git shim uses these.
#[cfg(unix)]
use {std::os::unix::process::ExitStatusExt, testkit::KillPoint};

#[test]
fn resolve_base_plain_rebase() {
    let r = Paused::new(false); r.first();
    r.f.write("src/file", b"chosen resolution\n");
    r.f.report(&["--json", "resolve"], "resolve", 0, "rebased");
    assert_eq!(r.f.status().text("base"), r.zone.as_str());
}

#[cfg(unix)]
#[test]
fn resolve_base_recovers_kill_before_record_rewrite() {
    let r = Paused::new(false); r.first(); let f = &r.f;
    f.write("src/file", b"chosen resolution\n");
    let dir = f.common.join("resolve-base-shim"); fs::create_dir(&dir).unwrap();
    testkit::write_git_path_first_call_kill_shim(&dir, &oplog_files::oplog_path(&f.common),
        r#""kind":"join-rebase".*"phase":"done""#, KillPoint::Before).unwrap();
    let mut cmd = f.command(&f.request, &["--json", "resolve"]);
    cmd.env("PATH", testkit::path_with_first(&dir));
    let out = testkit::run_with_kill_gate(&mut cmd, &f.common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    assert_eq!(f.last_move().record.kind, "join-rebase");
    assert_eq!(f.git.commit_info(&f.head()).unwrap().parents, vec![r.zone.clone()]);
    let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.base, f.base); assert!(record.partners.is_empty());

    crate::json::read(f.app(&["--json", "save", "Finish the killed resolve."]), "save", 0);
    let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.base, r.zone); assert!(record.partners.is_empty());
}

#[cfg(unix)]
#[test]
fn resolve_recovers_after_rebase_ref_update_once() {
    let r = Paused::new(false); r.first(); let f = &r.f;
    f.write("src/file", b"chosen resolution\n");
    crate::json::read(f.app(&["--json", "--actor", "harness", "snapshot"]), "snapshot", 0);
    let dir = f.common.join("resolve-after-ref"); fs::create_dir(&dir).unwrap();
    testkit::write_git_path_kill_shim(&dir, 1, KillPoint::After).unwrap();
    let mut cmd = f.command(&f.request, &["--json", "resolve"]);
    cmd.env("PATH", testkit::path_with_first(&dir));
    let out = testkit::run_with_kill_gate(&mut cmd, &f.common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    let new = f.head(); assert_ne!(new, r.old);
    assert_eq!(f.git.commit_info(&new).unwrap().parents, vec![r.zone.clone()]);
    let files = oplog_files::Files::at(&f.common);
    let log = oplog::read_valued_log_in(files.store()).unwrap();
    let records: Vec<_> = log.records.iter().filter(|v| v.record.kind == "join-rebase").collect();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].record.phase, wuji_types::OpPhase::Intent);
    assert!(oplog::open_intent_in(files.store(), &records[0].record.op_id).unwrap().is_some());
    f.report(&["--json", "resolve"], "resolve", 0, "rebased");
    assert_eq!(f.head(), new);
    let log = oplog::read_valued_log_in(files.store()).unwrap();
    assert_eq!(log.records.iter().filter(|v| v.record.kind == "join-rebase" && v.record.phase == wuji_types::OpPhase::Done).count(), 1);
    assert_eq!(oplog::open_intent_in(files.store(), &records[0].record.op_id).unwrap(), None);
}

#[cfg(unix)]
#[test]
fn resolve_recovers_saved_rebase_before_ref_update_once() {
    let r = Paused::new(false); r.first(); let f = &r.f;
    f.write("src/file", b"chosen resolution\n");
    crate::json::read(f.app(&["--json", "--actor", "harness", "snapshot"]), "snapshot", 0);
    let dir = f.common.join("resolve-before-ref"); fs::create_dir(&dir).unwrap();
    testkit::write_git_path_shim(&dir, br#"worker=$PPID
if ! has_arg --git-common-dir "$@" && ! has_arg check-ref-format "$@"; then exec "$real_git" "$@"; fi
if ! grep -qs '"rebased_to":"[0-9a-f]' "$WUJI_TEST_RESOLVE_STATE"; then exec "$real_git" "$@"; fi
printf 'armed\n' > "$TESTKIT_GATE_ARMED"
kill -KILL "$worker"
IFS= read -r release < "$TESTKIT_GATE_RELEASE"
[ "$release" = release ] || exit 97
if kill -0 "$worker" 2>/dev/null; then
  printf 'not-reaped\n' > "$TESTKIT_GATE_ACK"
else
  printf 'reaped\n' > "$TESTKIT_GATE_ACK"
fi
"#).unwrap();
    let mut cmd = f.command(&f.request, &["--json", "resolve"]);
    cmd.env("PATH", testkit::path_with_first(&dir)).env("WUJI_TEST_RESOLVE_STATE", &r.state);
    let out = testkit::run_with_kill_gate(&mut cmd, &f.common).unwrap();
    assert_eq!(out.status.signal(), Some(9), "{out:?}");
    assert_eq!(f.head(), r.old);
    let state = fs::read_to_string(&r.state).unwrap();
    let (_, saved) = state.split_once("\"rebased_to\":\"").unwrap();
    let saved = wuji_types::Oid::parse(&saved[..40]).unwrap();
    assert_eq!(f.git.commit_info(&saved).unwrap().parents, vec![r.zone.clone()]);
    f.report(&["--json", "resolve"], "resolve", 0, "rebased");
    assert_eq!(f.head(), saved);
    let files = oplog_files::Files::at(&f.common);
    let log = oplog::read_valued_log_in(files.store()).unwrap();
    assert_eq!(log.records.iter().filter(|v| v.record.kind == "join-rebase" && v.record.phase == wuji_types::OpPhase::Done).count(), 1);
    assert_eq!(log.records.iter().filter(|v| v.record.kind == "join-rebase" && v.record.phase == wuji_types::OpPhase::Intent).count(), 1);
}

#[test]
fn resolve_base_rewrite_failure_finishes_on_save() {
    let r = Paused::new(false); r.first(); let f = &r.f;
    f.write("src/file", b"chosen resolution\n");
    let index = raw(&f.local(), &["ls-files", "--stage", "-z"]);
    let temp = f.git.git_dir(&f.request).unwrap().join("wuji-folder.json.tmp");
    fs::create_dir(&temp).unwrap();
    let out = f.app(&["--json", "resolve"]); fs::remove_dir(&temp).unwrap();
    let new = f.head(); assert_ne!(new, r.old);
    let report = crate::json::check(out, "resolve", 5, "failed");
    let prefix = format!("rebased: {REQUEST} moved from {} to {new}; the folder record was not rewritten and the folder did not move:", r.old);
    assert!(report.strings("lines").iter().any(|line| line.starts_with(&prefix)), "{:?}", report.lines());
    assert_eq!(raw(&f.local(), &["ls-files", "--stage", "-z"]), index);
    assert_eq!(fs::read(f.request.join("src/file")).unwrap(), b"chosen resolution\n");
    assert!(!f.request.join("src/upstream").exists());
    crate::json::read(f.app(&["--json", "save", "Finish the failed resolve."]), "save", 0);
    let record = folders::make::read_recorded_base(&System, &f.git.git_dir(&f.request).unwrap()).unwrap().unwrap();
    assert_eq!(record.base, r.zone); assert!(record.partners.is_empty());
    assert_eq!(fs::read(f.request.join("src/upstream")).unwrap(), b"advanced zone work\n");
}
