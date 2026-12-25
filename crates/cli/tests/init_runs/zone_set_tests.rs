// codechi:test zit

use std::fs;

use wuji_api::GitRepo;
use wuji_types::{JsonValue, LockName, LockRecord};
use crate::{json::{self, Value}, support::{with_store, Fixture, ZoneConfig}};

struct Case {
    name: &'static str,
    args: &'static [&'static str],
    exit: i32,
    outcome: &'static str,
    zone: &'static str,
    old: Option<&'static [&'static str]>,
    new: &'static [&'static str],
    line: &'static str,
    roots: Option<(&'static [&'static str], &'static str)>,
    added: bool,
}

fn array(items: &[&str]) -> Value {
    Value::Texts(items.iter().map(|s| (*s).to_string()).collect())
}

fn member<'a>(object: &'a JsonValue, key: &str) -> &'a JsonValue {
    let JsonValue::Object(fields) = object else { panic!("not an object: {object:?}") };
    &fields.iter().find(|(name, _)| name == key).unwrap().1
}

#[test]
fn zone_set_cases() {
    let cases = [
        Case { name: "set", args: &["core=lib,tools"], exit: 0, outcome: "set", zone: "core", old: Some(&["src", "sub"]), new: &["lib", "tools"], line: "zone core paths: src, sub -> lib, tools", roots: None, added: false },
        Case { name: "already-set", args: &["core=src,sub"], exit: 0, outcome: "already-set", zone: "core", old: Some(&["src", "sub"]), new: &["src", "sub"], line: "zone core paths: src, sub -> src, sub", roots: None, added: false },
        Case { name: "add", args: &["new=lib", "--add"], exit: 0, outcome: "set", zone: "new", old: None, new: &["lib"], line: "zone new paths: (not listed) -> lib", roots: None, added: true },
        Case { name: "add-existing", args: &["core=lib", "--add"], exit: 0, outcome: "set", zone: "core", old: Some(&["src", "sub"]), new: &["lib"], line: "zone core paths: src, sub -> lib", roots: None, added: false },
        Case { name: "root-files", args: &["core=lib", "--root-file", "one", "--root-file", "two"], exit: 0, outcome: "set", zone: "core", old: Some(&["src", "sub"]), new: &["lib"], line: "zone core paths: src, sub -> lib", roots: Some((&["one", "two"], "root files: root.txt -> one, two")), added: false },
        Case { name: "root-files-none", args: &["core=lib", "--root-files-none"], exit: 0, outcome: "set", zone: "core", old: Some(&["src", "sub"]), new: &["lib"], line: "zone core paths: src, sub -> lib", roots: Some((&[], "root files: root.txt -> (none)")), added: false },
        Case { name: "empty", args: &["core="], exit: 0, outcome: "set", zone: "core", old: Some(&["src", "sub"]), new: &[], line: "zone core paths: src, sub -> (none)", roots: None, added: false },
        Case { name: "whole-tree", args: &["core=."], exit: 0, outcome: "set", zone: "core", old: Some(&["src", "sub"]), new: &["."], line: "zone core paths: src, sub -> .", roots: None, added: false },
        Case { name: "unknown", args: &["missing=lib"], exit: 3, outcome: "refused", zone: "missing", old: None, new: &[], line: "", roots: None, added: false },
        Case { name: "bad-name", args: &["bad/name=lib", "--add"], exit: 2, outcome: "usage", zone: "bad/name", old: None, new: &[], line: "", roots: None, added: false },
        Case { name: "bad-dot-name", args: &["..=lib", "--add"], exit: 2, outcome: "usage", zone: "..", old: None, new: &[], line: "", roots: None, added: false },
        Case { name: "conflicting-roots", args: &["core=lib", "--root-file", "one", "--root-files-none"], exit: 2, outcome: "usage", zone: "core", old: None, new: &[], line: "", roots: None, added: false },
        Case { name: "empty-path", args: &["core=a,,b"], exit: 2, outcome: "usage", zone: "core", old: None, new: &[], line: "", roots: None, added: false },
        Case { name: "busy", args: &["core=lib"], exit: 4, outcome: "busy", zone: "core", old: None, new: &[], line: "", roots: None, added: false },
    ];
    let mut failures = Vec::new();
    for case in cases {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let mut config = f.init_args.clone();
            config.zones.insert("alpha".into(), ZoneConfig { paths: vec!["other".into()] });
            config.floor_bytes = 12345;
            f.configure(&config);
            let setup = f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--replace", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "alpha=other", "--zone", "core=src,sub", "--root-file", "root.txt", "--build-dir", "d/", "--floor-bytes", "12345", "--receipts", "receipts/**", "--require-land", "approval", "--require-publish", "tests-passed"]).output().unwrap();
            json::check(setup, "init", 0, "replaced");
            let path = f.common.join("wuji/config.json");
            let before = fs::read_to_string(&path).unwrap();
            let before_count = f.records().len();
            let lock = if case.name == "busy" {
                let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "zone-set-held".into(), since: 1700000000 };
                Some(with_store(&f.common, |store| oplog::acquire_lock_in(store, &LockName::Folders, &holder).unwrap()))
            } else { None };
            let mut args = vec!["--json", "--actor", "test", "zone", "set"];
            args.extend_from_slice(case.args);
            let output = f.command(f.git.repo(), &args).env("WUJI_FOLDERS_WAIT_SECS", "0").output().unwrap();
            if let Some(lock) = lock { oplog::release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), &lock).unwrap(); }
            let report = json::check(output, "zone", case.exit, case.outcome);
            let after = fs::read_to_string(&path).unwrap();
            assert_eq!(f.records().len(), before_count, "{}", case.name);
            if case.exit != 0 || case.outcome == "already-set" { assert_eq!(after, before, "{}", case.name); }
            if case.name == "unknown" {
                assert_eq!(report.strings("lines"), &["zone missing is not in the Wuji config, whose zones are: alpha, core", "nothing was written"]);
                assert!(report.text("next").starts_with("ccwuji "));
                assert!(report.text("next").ends_with(" --add"));
                return;
            }
            if case.name == "bad-name" || case.name == "bad-dot-name" {
                assert!(report.lines().contains(case.zone));
                return;
            }
            if case.exit != 0 { return; }
            assert_eq!(report.text("zone"), case.zone);
            assert_eq!(report.flag("added"), case.added);
            assert_eq!(report.object("paths"), &[("old".into(), case.old.map_or(Value::Null, array)), ("new".into(), array(case.new))]);
            let mut lines = vec![case.line.to_string()];
            if let Some((roots, line)) = case.roots {
                assert_eq!(report.object("root_files"), &[("old".into(), array(&["root.txt"])), ("new".into(), array(roots))]);
                lines.push(line.into());
            } else { assert!(report.is_null("root_files")); }
            lines.push("a folder made from now on takes these; one already made keeps its paths until it is refreshed".into());
            assert_eq!(report.strings("lines"), lines);
            assert_eq!(report.text("next"), "ccwuji folder refresh <zone folder path> --actor <name>");
            let old_json = wuji_types::parse_json(&before).unwrap();
            let new_json = wuji_types::parse_json(&after).unwrap();
            assert_eq!(member(&old_json, "evidence"), &JsonValue::Object(vec![
                ("land".into(), JsonValue::Array(vec![JsonValue::String("approval".into())])),
                ("publish".into(), JsonValue::Array(vec![JsonValue::String("tests-passed".into())])),
            ]));
            assert_eq!(member(&new_json, "evidence"), member(&old_json, "evidence"));
            let JsonValue::Object(old_fields) = &old_json else { panic!("config is not an object") };
            for (key, value) in old_fields {
                if key != "zones" && key != "root_files" { assert_eq!(member(&new_json, key), value, "{key}"); }
            }
            assert_eq!(member(&new_json, "floor_bytes"), &JsonValue::Number(12345));
            assert_eq!(member(&new_json, "receipts"), &JsonValue::Array(vec![JsonValue::String("receipts/**".into())]));
            let old_zones = member(&old_json, "zones");
            let new_zones = member(&new_json, "zones");
            assert_eq!(member(new_zones, "alpha"), member(old_zones, "alpha"));
            if case.added { assert_eq!(member(new_zones, "core"), member(old_zones, "core")); }
            assert_eq!(member(member(new_zones, case.zone), "paths"), &JsonValue::Array(case.new.iter().map(|s| JsonValue::String((*s).into())).collect()));
            let roots = case.roots.map_or(&["root.txt"][..], |(roots, _)| roots);
            assert_eq!(member(&new_json, "root_files"), &JsonValue::Array(roots.iter().map(|s| JsonValue::String((*s).into())).collect()));
        });
        if result.is_err() { failures.push(case.name); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}

#[test]
fn zone_set_keeps_json_keys_and_leaves_toml_merge_rules_out() {
    let f = Fixture::new();
    let mut config = f.init_args.clone();
    config.zones.insert("alpha".into(), ZoneConfig { paths: vec!["other".into()] });
    config.floor_bytes = 12345;
    f.configure(&config);
    let path = f.common.join("wuji/config.json");
    let mut config: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    config["join_wait_seconds"] = serde_json::json!(90);
    config["merge"] = serde_json::json!({"union_tables": {"Cargo.toml": "package"}});
    fs::write(&path, serde_json::to_vec(&config).unwrap()).unwrap();
    let setup = f.command(f.git.repo(), &["--json", "--actor", "test", "init", "--", "--replace", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "alpha=other", "--zone", "core=src,sub", "--root-file", "root.txt", "--build-dir", "d/", "--floor-bytes", "12345", "--receipts", "receipts/**", "--require-land", "approval", "--require-publish", "tests-passed"]).output().unwrap();
    json::check(setup, "init", 0, "replaced");
    fs::write(f.common.join("wuji/config.toml"), "[merge]\nunion_tables = { \"Cargo.lock\" = \"package\" }\n").unwrap();
    let args = ["--json", "--actor", "test", "zone", "set", "core=lib"];
    json::check(f.command(f.git.repo(), &args).output().unwrap(), "zone", 0, "set");
    let config = wuji_types::parse_json(&fs::read_to_string(f.common.join("wuji/config.json")).unwrap()).unwrap();
    let second = f.command(f.git.repo(), &args).output().unwrap();
    assert_eq!(member(&config, "join_wait_seconds"), &JsonValue::Number(90));
    let tables = member(member(&config, "merge"), "union_tables");
    assert_eq!(member(tables, "Cargo.toml"), &JsonValue::String("package".into()));
    let JsonValue::Object(tables) = tables else { panic!("union_tables is not an object") };
    assert!(!tables.iter().any(|(file, _)| file == "Cargo.lock"));
    json::check(second, "zone", 0, "already-set");
}

#[test]
fn zone_set_with_bad_config_is_usage_and_changes_nothing() {
    let f = Fixture::new();
    let path = f.common.join("wuji").join("config.json");
    fs::write(&path, "not a config").unwrap();
    let before = fs::read_to_string(&path).unwrap();
    f.report(&["--json", "--actor", "test", "zone", "set", "core=lib"], "zone", 2, "bad-config");
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
}
