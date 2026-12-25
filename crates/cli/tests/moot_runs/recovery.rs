// codechi:test rit
use crate::{json, moot::{config, Moot}, support::{raw, with_store, Fixture, ZONE}};
use std::{fs, os::unix::process::ExitStatusExt};
use testkit::{path_with_first, run_with_kill_gate, write_git_path_verb_kill_shim, KillPoint};
use wuji_api::GitRepo;
use wuji_types::OpPhase;

#[test]
fn next_locked_verb_records_recovery_after_killed_land() {
    let f = Fixture::new(); config(&f, "--moot");
    raw(&f.git, &["checkout", "-q", "--detach"]);
    raw(&f.git, &["branch", "integration", f.base.as_str()]);
    let zone = f.commit(&f.base, &[("src/file", b"zone change\n")], "zone change\n");
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    let squash = json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "squash", "core"]).output().unwrap(), "squash", 0, "squashed");
    let commit = squash.text("commit").to_owned();
    let shim = f.root.join("kill-shim"); fs::create_dir(&shim).unwrap();
    write_git_path_verb_kill_shim(&shim, "update-ref", 1, KillPoint::After).unwrap();
    let mut land = f.command(f.git.repo(), &["--json", "--actor", "test", "land", &commit]);
    land.env("PATH", path_with_first(&shim)).env("CCWUJI_MOOT", "0");
    let killed = run_with_kill_gate(&mut land, &f.common).unwrap();
    assert_eq!(killed.status.signal(), Some(9), "{killed:?}");
    let records = f.records();
    let intent = records.iter().rev().find(|r| r.kind == "land" && r.phase == OpPhase::Intent).expect("killed land left an intent");
    assert!(with_store(&f.common, |store| oplog::open_intent_in(store, &intent.op_id).unwrap()).is_some());
    let moot = Moot::new("ok");
    let out = moot.run(&f, f.git.repo(), &["--json", "--actor", "test", "squash", "core"], "1", "positive");
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let record = moot.one("positive", "recovery", "squash", 0);
    let done = format!("\"op\":\"{}\",\"closed\":\"done\"", intent.op_id);
    let rolled_back = format!("\"op\":\"{}\",\"closed\":\"rolled-back\"", intent.op_id);
    assert!(record.contains(&done) || record.contains(&rolled_back), "{record}");
}
