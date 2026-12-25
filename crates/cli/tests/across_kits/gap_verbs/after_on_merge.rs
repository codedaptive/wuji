// codechi:test rit
//! SPEC-cli 06/ADR 0047: run_after_publish joins Land zone replay with the Folders merge record and Gitio index.
//! A zone branch may advance while its test folder stays on its recorded partner merge until an explicit refresh.
use crate::{after_publish::fixture::World, json, support::raw};
use std::fs;
use wuji_api::{GitFolder, GitObjects, GitRepo};
use wuji_types::Oid;

#[test]
fn after_publish_reports_on_merge_and_preserves_that_zone_folder_until_plain_refresh() {
    let w = World::new();
    w.b_join("local", &[("src/b-only", b"b's own contribution\n")]);
    w.core(&[("src/file", b"published core contribution\n")]);
    let (_, origin) = w.publish();
    let path = w.b.to_str().unwrap();
    let merge_report = json::read(w.s.command(w.s.f.git.repo(),
        &["folder", "refresh", path, "--with", "core"]).output().unwrap(), "folder", 0);
    let merge = Oid::parse(merge_report.text("merge")).unwrap();
    assert_eq!(w.s.f.git.index_tree(&w.b).unwrap(), w.s.f.git.commit_info(&merge).unwrap().tree);
    let before_tip = w.tip("b");
    let folder = w.folder_state(&w.b);
    let record_path = w.s.f.git.git_dir(&w.b).unwrap().join("wuji-folder.json");
    let record = fs::read(&record_path).unwrap();
    let cone = raw(&w.git(&w.b), &["sparse-checkout", "list"]);
    let report = w.after(0, "after-published");
    assert_eq!(report.strings("on_merge"), &[path]);
    assert!(report.strings("lines").iter().any(|line| line.starts_with(&format!("left {path}: on a partner merge"))));
    assert!(!report.strings("folders_moved").contains(&path.to_string()));
    assert!(report.strings("conflicted").is_empty());
    let tip = w.tip("b");
    assert_ne!(tip, before_tip, "the branch replay still happens; only the zone folder is left");
    assert_eq!(w.s.f.git.commit_info(&tip).unwrap().parents, vec![origin.clone()]);
    assert_eq!(w.folder_state(&w.b), folder);
    assert_eq!(fs::read(&record_path).unwrap(), record);
    assert_eq!(raw(&w.git(&w.b), &["sparse-checkout", "list"]), cone);
    w.assert_origin(&origin);
    json::read(w.s.command(w.s.f.git.repo(), &["folder", "refresh", path]).output().unwrap(), "folder", 0);
    w.folder_at(&w.b, &tip, &[("src/b-only", b"b's own contribution\n"), ("src/file", b"published core contribution\n")]);
    assert_ne!(fs::read(&record_path).unwrap(), record, "the refresh clears the merge marker");
    let repeat = w.after(0, "after-published");
    assert!(repeat.strings("on_merge").is_empty());
}
