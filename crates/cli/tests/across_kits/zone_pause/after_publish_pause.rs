// codechi:test zit
use super::fixture::{conflict, field, pause_path, paused};
use crate::{json::{self, Value}, support::{raw, write}};
use std::fs;
use wuji_api::GitRepo;

#[test]
fn after_publish_reports_and_preserves_a_paused_zone() {
    let (w, tip, _) = conflict();
    let report = paused(&w);
    let pause = pause_path(&w);
    assert!(pause.exists());
    let entries = report.items("paused");
    assert_eq!(entries.len(), 1);
    let Value::Object(item) = &entries[0] else { panic!("paused entry: {:?}", entries[0]) };
    field(item, "zone", Value::Text("b".into()));
    field(item, "folder", Value::Text(w.b.display().to_string()));
    field(item, "commit", Value::Text(tip.to_string()));
    assert_eq!(report.text("next"), format!("cd {}, then ccwuji resolve --actor <name>", w.b.display()));
    let before = fs::read(&pause).unwrap();
    let folder = w.folder_state(&w.b);
    let again = w.s.app(&["after-publish", "--move", "b"], 0, "after-published");
    let Value::Object(item) = &again.items("paused")[0] else { panic!("missing paused object") };
    field(item, "zone", Value::Text("b".into()));
    field(item, "folder", Value::Text(w.b.display().to_string()));
    field(item, "commit", Value::Text(tip.to_string()));
    assert_eq!(w.tip("b"), tip);
    assert_eq!(fs::read(pause).unwrap(), before);
    assert_eq!(w.folder_state(&w.b), folder);
}

#[test]
fn status_reports_zone_pause() {
    let (w, tip, origin) = conflict();
    paused(&w);
    let report = json::read(w.s.f.command(&w.b, &["--json", "status"]).output().unwrap(), "status", 0);
    let item = report.object("paused");
    field(item, "commit", Value::Text(tip.to_string()));
    field(item, "onto", Value::Text(origin.to_string()));
    field(item, "files", Value::Texts(vec!["src/file".into()]));
    assert_eq!(report.text("next"), "ccwuji resolve --actor <name>");
}

macro_rules! paused_verb {
    ($name:ident, $in_zone:expr, $words:expr) => {
        #[test]
        fn $name() {
            let (w, tip, _) = conflict();
            paused(&w);
            write(&w.b, "src/file", b"not yet resolved\n");
            let pause = pause_path(&w);
            let before = fs::read(&pause).unwrap();
            let folder = w.folder_state(&w.b);
            let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
            let cwd = if $in_zone { w.b.as_path() } else { w.s.f.git.repo() };
            let report = w.s.run(cwd, $words, 3, "zone-paused");
            assert_eq!(report.text("next"), format!("cd {}, then ccwuji resolve --actor <name>", w.b.display()));
            assert_eq!(w.tip("b"), tip);
            assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
            assert_eq!(fs::read(pause).unwrap(), before);
            assert_eq!(w.folder_state(&w.b), folder);
        }
    };
}
paused_verb!(commit_files_refuses_paused_zone, true, &["commit-files", "src/file"]);
paused_verb!(squash_refuses_paused_zone, false, &["squash", "b"]);
paused_verb!(squash_fix_refuses_paused_zone, false, &["squash", "b", "--fix", "first"]);
paused_verb!(squash_without_refuses_paused_zone, false, &["squash", "b", "--without", "first"]);

#[test]
fn restore_refuses_paused_zone() {
    let (w, tip, _) = conflict();
    let op = w.s.f.records().into_iter().find(|r| r.moves.iter().any(|m| m.refname == "refs/heads/zone/b")).unwrap().op_id;
    paused(&w);
    let pause = pause_path(&w);
    let before = fs::read(&pause).unwrap();
    let refs = raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let report = w.s.app(&["restore", &op, "refs/heads/zone/b"], 3, "zone-paused");
    assert_eq!(report.text("next"), format!("cd {}, then ccwuji resolve --actor <name>", w.b.display()));
    assert_eq!(w.tip("b"), tip);
    assert_eq!(raw(&w.s.f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(fs::read(pause).unwrap(), before);
}

#[test]
fn conflicting_zone_without_folder_is_listed_without_a_pause() {
    let (w, tip, _) = conflict();
    raw(&w.s.f.git, &["worktree", "unlock", w.b.to_str().unwrap()]);
    raw(&w.s.f.git, &["worktree", "remove", w.b.to_str().unwrap()]);
    let report = paused(&w);
    assert!(report.strings("conflicted").contains(&"b".into()));
    assert!(report.strings("paused").is_empty());
    assert_eq!(
        report.text("next"),
        "ccwuji folder zone b <path> --actor <name>, then ccwuji after-publish --move b --actor <name>"
    );
    assert_eq!(w.tip("b"), tip);
}
