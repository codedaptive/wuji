// codechi:test zit
use std::fs;

use crate::{json, support::Fixture};
use serde_json::{json as value, Value};
use wuji_api::GitRepo;

fn held_value(f: &Fixture, evidence: &Value) {
    let path = f.common.join("wuji/config.json");
    let mut config: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    config["evidence"] = evidence.clone();
    fs::write(path, serde_json::to_vec(&config).unwrap()).unwrap();
}

fn config(f: &Fixture) -> Value {
    serde_json::from_slice(&fs::read(f.common.join("wuji/config.json")).unwrap()).unwrap()
}

fn replace_keeps_evidence(evidence: Value) {
    let f = Fixture::new();
    held_value(&f, &evidence);
    let args = ["--json", "--actor", "test", "init", "--", "--replace", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "changed.txt"];
    json::check(f.command(f.git.repo(), &args).output().unwrap(), "init", 0, "replaced");
    let after = config(&f);
    assert_eq!(after["evidence"], evidence);
    assert_eq!(after["root_files"], value!(["changed.txt"]));
}

macro_rules! replace_rows {
    ($($name:ident: $evidence:expr),* $(,)?) => { $(
        #[test] fn $name() { replace_keeps_evidence($evidence); }
    )* };
}
replace_rows! {
    init_replace_keeps_object_evidence: value!({"land":["tests"],"publish":[],"hotfix":["x"]}),
    init_replace_keeps_non_object_evidence: value!(["uninterpreted", 12, false]),
}

fn zone_set_keeps_evidence(evidence: Value) {
    let f = Fixture::new();
    held_value(&f, &evidence);
    let args = ["--json", "--actor", "test", "zone", "set", "core=lib"];
    json::check(f.command(f.git.repo(), &args).output().unwrap(), "zone", 0, "set");
    let after = config(&f);
    assert_eq!(after["evidence"], evidence);
    assert_eq!(after["zones"]["core"]["paths"], value!(["lib"]));
}

macro_rules! zone_rows {
    ($($name:ident: $evidence:expr),* $(,)?) => { $(
        #[test] fn $name() { zone_set_keeps_evidence($evidence); }
    )* };
}
zone_rows! {
    zone_set_keeps_object_evidence: value!({"land":["tests"],"publish":[],"hotfix":["x"]}),
    zone_set_keeps_non_object_evidence: value!("uninterpreted"),
}

#[test]
fn init_require_land_is_unknown() {
    let f = Fixture::new();
    let args = ["--json", "--actor", "test", "init", "--", "--require-land", "tests"];
    let report = json::check(f.command(f.git.repo(), &args).output().unwrap(), "init", 2, "usage");
    assert!(report.lines().contains("--require-land"));
}

#[test]
fn init_repeat_ignores_held_evidence() {
    let f = Fixture::new();
    let args = ["--json", "--actor", "test", "init", "--", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--root-file", "root.txt"];
    let mut replace = args.to_vec();
    replace.push("--replace");
    json::read(f.command(f.git.repo(), &replace).output().unwrap(), "init", 0);
    let evidence = value!({"land":["tests"],"publish":[],"hotfix":["x"]});
    held_value(&f, &evidence);
    json::check(f.command(f.git.repo(), &args).output().unwrap(), "init", 0, "already-done");
    assert_eq!(config(&f)["evidence"], evidence);
}
