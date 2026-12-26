// codechi:test zit
use std::fs;

use crate::{json, support::{raw, write, Fixture}};
use wuji_api::{GitRefs, GitRepo};
use wuji_types::{branch_lock_key, LockName, LockRecord};

#[test]
fn checkout_undo_refuses_an_invalid_snapshot_ref_before_the_lock() {
    let f = Fixture::plain();
    let checkout = f.root.join("checkout");
    json::check(f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "new", "../checkout", "--parent", "main", "--branch", "feature", "--paths", "src"]).output().unwrap(), "folder", 0, "made");
    write(&checkout, "src/file", b"checkout work\n");
    json::check(f.command(&checkout, &["--json", "save", "checkout work"]).output().unwrap(), "save", 0, "saved");
    assert_ne!(f.git.read_ref("refs/heads/feature").unwrap().unwrap(), f.base);
    assert!(f.records().iter().any(|record| record.kind == "save"));

    let record_path = f.git.git_dir(&checkout).unwrap().join("wuji-folder.json");
    let mut record: serde_json::Value = serde_json::from_slice(&fs::read(&record_path).unwrap()).unwrap();
    assert_eq!(record["branch"], "refs/heads/feature");
    record["branch"] = "refs/heads/bad..name".into();
    fs::write(record_path, serde_json::to_vec(&record).unwrap()).unwrap();

    crate::support::join_wait(&f.common, 0);
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let log = f.log();
    assert!(log.is_some());
    let holder = LockRecord {
        start: None,
        pid: std::process::id(), host: oplog_files::host_name().unwrap(),
        key: "held-for-checkout-undo".into(), since: 1700000000,
    };
    let held = crate::support::with_store(&f.common, |store| {
        oplog::acquire_lock_in(store, &LockName::Join(branch_lock_key("main")), &holder)
    }).unwrap();
    let output = f.command(&checkout, &["--json", "undo"]).output().unwrap();
    crate::support::release_held_lock(&held).unwrap();
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(value["owner"].is_null());
    let report = json::check(output, "undo", 5, "failed");
    assert_eq!(report.strings("lines"), &["refs/wuji/checkout-snap/bad..name is not a valid ref name"]);
    assert_eq!(report.text("next"), "repeat the same command");
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(f.log(), log);
}
