// codechi:test zit
use wuji_system::System;
use crate::{json, support::{fixture_partners::Partners, REQUEST, SNAP}};
use wuji_api::{GitRefs, GitRepo};
use std::fs;

#[test]
fn join_nothing_beyond_partners_is_refused_and_moves_nothing() {
    let f = Partners::new(); let merge = f.set();
    f.commit_request("src/core/c.txt", b"changed\n");
    fs::write(f.request.join("src/core/c.txt"), b"core base\n").unwrap();
    json::check(f.command(&f.request, &["--json", "save", "Put core back"]), "save", 0, "saved");
    let (request, zone, web) = (f.tip(REQUEST), f.zone(), f.tip("refs/heads/zone/web"));
    let git_dir = f.git.git_dir(&f.request).unwrap();
    let record = folders::make::read_recorded_base(&System, &git_dir).unwrap().unwrap();
    let snapshot = f.git.read_ref(SNAP).unwrap();

    let report = json::read(f.app("join"), "join", 3);
    assert_eq!(report.text("outcome"), "nothing-to-join");
    assert_eq!(report.strings("lines"), [
        "core/task changes nothing beyond its partners web",
        "nothing was joined; its commits and snapshots are kept",
    ]);
    assert_eq!(report.text("owner"), "core/task");
    assert_eq!(report.text("next"), "check that the folder's own work is saved (ccwuji status), then ccwuji join");
    let base = report.object("base");
    assert_eq!(base.len(), 2);
    assert!(base.contains(&("commit".into(), json::Value::Text(merge.as_str().into()))));
    let Some((_, json::Value::Items(partners))) = base.iter().find(|(key, _)| key == "partners") else { panic!("expected base partners") };
    let [json::Value::Object(partner)] = partners.as_slice() else { panic!("expected one partner") };
    assert_eq!(partner.len(), 2);
    assert!(partner.contains(&("zone".into(), json::Value::Text("web".into()))));
    assert!(partner.contains(&("tip".into(), json::Value::Text(f.web.as_str().into()))));

    assert_eq!(f.tip(REQUEST), request);
    assert_eq!(f.zone(), zone);
    assert_eq!(f.tip("refs/heads/zone/web"), web);
    assert_eq!(folders::make::read_recorded_base(&System, &git_dir).unwrap().unwrap(), record);
    assert_eq!((record.base, record.partners.len()), (merge, 1));
    assert_eq!(f.git.read_ref(SNAP).unwrap(), snapshot);
}

#[test]
fn join_nothing_from_an_unsaved_folder_writes_the_first_snapshot_ref() {
    let f = Partners::new(); let merge = f.set();
    f.commit_request("src/core/c.txt", b"changed\n");
    f.commit_request("src/core/c.txt", b"core base\n");
    let (request, zone, web) = (f.tip(REQUEST), f.zone(), f.tip("refs/heads/zone/web"));
    let git_dir = f.git.git_dir(&f.request).unwrap();
    let record = folders::make::read_recorded_base(&System, &git_dir).unwrap().unwrap();
    assert!(f.git.read_ref(SNAP).unwrap().is_none());

    let report = json::read(f.app("join"), "join", 3);
    assert_eq!(report.text("outcome"), "nothing-to-join");
    assert_eq!(report.strings("lines"), [
        "the snapshot ref moved as the work was saved first",
        "core/task changes nothing beyond its partners web",
        "nothing was joined; its commits and snapshots are kept",
    ]);
    assert_eq!(report.text("owner"), "core/task");
    assert!(f.git.read_ref(SNAP).unwrap().is_some());
    assert_eq!(f.tip(REQUEST), request);
    assert_eq!(f.zone(), zone);
    assert_eq!(f.tip("refs/heads/zone/web"), web);
    assert_eq!(folders::make::read_recorded_base(&System, &git_dir).unwrap().unwrap(), record);
    assert_eq!((record.base, record.partners.len()), (merge, 1));
}
