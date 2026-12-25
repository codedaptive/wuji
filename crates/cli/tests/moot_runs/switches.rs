// codechi:test rit
use crate::{json, moot::{config, Moot}, support::{Fixture, OwnDir}};
use std::{fs, os::unix::fs::symlink};
use wuji_api::GitRepo;

// The negative child is exec'd before the witness is started. A delayed negative fake can still
// append after the witness handshake: that scheduler race limits this absence proof.
fn negative(case: &str) {
    let f = Fixture::new();
    config(&f, if case == "config-off" { "--moot-off" } else { "--moot" });
    let moot = Moot::new("ok");
    let (args, mode, verb, outcome) = match case {
        "save" => { f.write("src/file", b"saved work\n"); (vec!["--json", "save", "Save work"], "", "save", "saved") }
        "join" => (vec!["--json", "join"], "", "join", "joined"),
        "off" => (vec!["--json", "join", "extra-arg"], "0", "join", "usage"),
        "config-off" => (vec!["--json", "join", "extra-arg"], "", "join", "usage"),
        _ => unreachable!(),
    };
    let out = moot.run(&f, &f.request, &args, mode, "negative");
    let exit = if case == "off" || case == "config-off" { 2 } else { 0 };
    json::check(out, verb, exit, outcome);
    let witness = moot.run(&f, &f.request, &["--json", "join", "extra-arg"], "1", "positive");
    assert_eq!(witness.status.code(), Some(2), "{witness:?}");
    moot.one("positive", "refusal", "join", 2);
}
macro_rules! negative_case {
    ($name:ident, $case:literal) => { #[test] fn $name() { negative($case); } };
}
negative_case!(saving_starts_nothing, "save");
negative_case!(joining_starts_nothing, "join");
negative_case!(environment_zero_overrides_on_config, "off");
negative_case!(config_off_starts_nothing, "config-off");

#[test]
fn environment_one_overrides_off_config() {
    let f = Fixture::new(); config(&f, "--moot-off"); let moot = Moot::new("ok");
    let out = moot.run(&f, &f.request, &["--json", "join", "extra-arg"], "1", "positive");
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    moot.one("positive", "refusal", "join", 2);
}

#[test]
fn absent_moot_executable_does_not_change_answer() {
    let f = Fixture::new(); config(&f, "--moot"); let dir = OwnDir::new();
    symlink(testkit::real_git(), dir.0.join("git")).unwrap();
    let run = |mode| f.command(&f.request, &["--json", "join", "extra-arg"])
        .env("PATH", &dir.0).env("CCWUJI_MOOT", mode).output().unwrap();
    assert!(!dir.0.join("mootx01").exists());
    let off = run("0"); let on = run("1");
    assert_eq!(off.status.code(), Some(2));
    assert_eq!(on.status, off.status); assert_eq!(on.stdout, off.stdout); assert_eq!(on.stderr, off.stderr);
}

fn same_answer(case: &str, json_format: bool) {
    let f = Fixture::new(); config(&f, "--moot"); let moot = Moot::new("ok");
    let mut args = Vec::new();
    if json_format { args.push("--json"); }
    args.push("join");
    if case == "refusal" { args.push("extra-arg"); } else { f.save_topic(); f.advance_zone(true); }
    let off = moot.run(&f, &f.request, &args, "0", "negative");
    assert_eq!(off.status.code(), Some(if case == "conflict" { 1 } else { 2 }), "{off:?}");
    if case == "conflict" {
        let state = f.local().git_dir(&f.request).unwrap().join("wuji-join.json");
        fs::remove_file(state).unwrap();
    }
    let on = moot.run(&f, &f.request, &args, "1", "positive");
    assert_eq!(on.status, off.status); assert_eq!(on.stdout, off.stdout); assert_eq!(on.stderr, off.stderr);
    moot.one("positive", case, "join", off.status.code().unwrap());
}
macro_rules! answer_case {
    ($name:ident, $case:literal, $json:literal) => { #[test] fn $name() { same_answer($case, $json); } };
}
answer_case!(plain_conflict_unchanged, "conflict", false);
answer_case!(json_conflict_unchanged, "conflict", true);
answer_case!(plain_refusal_unchanged, "refusal", false);
answer_case!(json_refusal_unchanged, "refusal", true);

fn failing_fake(behavior: &str) {
    let f = Fixture::new(); config(&f, "--moot"); let moot = Moot::new(behavior);
    let args = ["--json", "join", "extra-arg"];
    let off = moot.run(&f, &f.request, &args, "0", "negative");
    let on = moot.run(&f, &f.request, &args, "1", "positive");
    assert_eq!(off.status.code(), Some(2));
    assert_eq!(on.status, off.status); assert_eq!(on.stdout, off.stdout); assert_eq!(on.stderr, off.stderr);
    moot.one("positive", "refusal", "join", 2);
    if behavior == "block" { moot.release(); }
}
#[test]
fn blocked_fake_does_not_delay_the_answer() { failing_fake("block"); }
#[test]
fn failing_fake_does_not_change_the_answer() { failing_fake("fail"); }
