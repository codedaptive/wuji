// codechi:test rit
use wuji_system::System;
use crate::{json::{check, Report, Value}, need_fixture::Need, observe::before, support::raw};
use wuji_api::GitFolder;
use wuji_types::{parse_json, JsonValue};
use std::{fs, path::PathBuf, process::Output};

fn report_without_old_fields(output: Output, exit: i32, outcome: &str, old: &[&str]) -> Report {
    let JsonValue::Object(fields) = parse_json(std::str::from_utf8(&output.stdout).unwrap()).unwrap()
        else { panic!("expected a JSON object") };
    for name in old {
        assert!(!fields.iter().any(|(key, _)| key == name), "obsolete top-level {name}");
    }
    check(output, "need", exit, outcome)
}

fn item(item: &Value, expected: &[(&str, Value)]) {
    let Value::Object(fields) = item else { panic!("expected object: {item:?}") };
    assert_eq!(fields.len(), expected.len());
    for (name, value) in expected {
        assert!(fields.iter().any(|(key, actual)| key == *name && actual == value), "{name}: {fields:?}");
    }
}

fn path(item_value: &Value, name: &str, added: bool, gap: bool) {
    item(item_value, &[("path", Value::Text(name.into())), ("added", Value::Bool(added)), ("gap", Value::Bool(gap))]);
}

#[test]
fn need_multiple_paths_record_each_new_path_and_gap_in_order() {
    let n = Need::new();
    n.report(&["--json", "need", "src"], 0, "needed");
    let log_path = n.f.common.join("wuji/needs.jsonl");
    let old_log = fs::read_to_string(&log_path).unwrap();
    let old_records = folders::need_records(&n.f.git, &System).unwrap().records.len();
    let refs = raw(&n.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let next = crate::observe::status_at(&n.f, &n.folder, "saved").text("next").to_string();
    let output = n.f.command(&n.folder, &["--json", "need", "src", "src/file", "sub"]).output().unwrap();
    let report = report_without_old_fields(output, 0, "needed", &["path", "gap"]);
    assert_eq!(report.strings("lines"), &[
        "src was already needed by this folder", "added src/file to this folder",
        "src/file is outside the work order: recorded as a gap", "added sub to this folder",
        "sub is outside the work order: recorded as a gap",
    ]);
    assert_eq!(report.text("next"), next);
    let items = report.items("paths"); assert_eq!(items.len(), 3);
    path(&items[0], "src", false, false); path(&items[1], "src/file", true, true); path(&items[2], "sub", true, true);
    assert_eq!(n.paths(), vec!["src", "src/file", "sub"]);
    assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), vec![PathBuf::from("src"), PathBuf::from("sub")]);
    assert_eq!(fs::read(n.folder.join("sub/keep")).unwrap(), b"keep\n");
    let records = folders::need_records(&n.f.git, &System).unwrap().records;
    assert_eq!(records.len(), old_records + 2);
    assert_eq!(records[old_records].path, "src/file"); assert_eq!(records[old_records + 1].path, "sub");
    let log = fs::read_to_string(log_path).unwrap();
    assert_eq!(log.strip_prefix(&old_log).unwrap().lines().count(), 2);
    assert_eq!(raw(&n.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
}

#[test]
fn need_multiple_paths_refuses_all_invalid_before_any_change() {
    let n = Need::new(); let old = before(&n.f, &n.folder);
    let cone = n.f.git.sparse_list(&n.folder).unwrap();
    let log = fs::read(n.f.common.join("wuji/needs.jsonl")).ok();
    let output = n.f.command(&n.folder, &["--json", "need", "../x", "sub", "not-present"]).output().unwrap();
    let report = report_without_old_fields(output, 3, "refused", &["path"]);
    let bad = "sparse path \"../x\" has a \".\", \"..\" or empty component";
    let missing = format!("not-present is not in the repository at the folder's commit {}", n.f.base);
    assert_eq!(report.strings("lines"), &[bad.to_string(), missing.clone(), "nothing changed".into()]);
    assert_eq!(report.text("owner"), "this request");
    assert_eq!(report.text("commit"), n.f.base.as_str());
    assert_eq!(report.text("next"), "ccwuji need with paths the repository holds at this folder's commit");
    let items = report.items("refused_paths"); assert_eq!(items.len(), 2);
    item(&items[0], &[("path", Value::Text("../x".into())), ("why", Value::Text(bad.into()))]);
    item(&items[1], &[("path", Value::Text("not-present".into())), ("why", Value::Text(missing))]);
    assert_eq!(before(&n.f, &n.folder), old);
    assert_eq!(n.f.git.sparse_list(&n.folder).unwrap(), cone);
    assert_eq!(fs::read(n.f.common.join("wuji/needs.jsonl")).ok(), log);
    assert!(!n.f.lock_path().exists());
}

#[test]
fn need_multiple_paths_deduplicates_after_cleaning() {
    let n = Need::new();
    let output = n.f.command(&n.folder, &["--json", "need", "sub", "sub/"]).output().unwrap();
    let report = report_without_old_fields(output, 0, "needed", &["path", "gap"]);
    assert_eq!(report.strings("lines"), &["added sub to this folder", "sub is outside the work order: recorded as a gap"]);
    let items = report.items("paths"); assert_eq!(items.len(), 1); path(&items[0], "sub", true, true);
    assert_eq!(n.paths(), vec!["sub"]);
    assert_eq!(folders::need_records(&n.f.git, &System).unwrap().records.len(), 1);
}
