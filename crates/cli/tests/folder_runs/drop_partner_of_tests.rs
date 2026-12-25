// codechi:test rit
use std::fs;
use crate::{json, support::{fixture_partners::Partners, write}};
use wuji_api::{GitFolder, GitRefs};

fn partner_drop(unsaved: bool, gone: bool) {
    let f = Partners::new();
    let target = f.repo.path.join("web-request");
    let branch = "refs/heads/req/web/other";
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "web", "other", target.to_str().unwrap(), "--paths", "web"]), "folder", 0, "made");
    write(&target, "web/saved", b"partner work\n");
    json::check(f.command(&target, &["--json", "save", "partner work"]), "save", 0, "saved");
    json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "request", "core", "task", f.request.to_str().unwrap(), "--paths", "src/core", "web", "--with", "web/other"]), "folder", 0, "made");
    let holder = f.git.worktree_list().unwrap().into_iter().find(|w| w.branch.as_deref() == Some("refs/heads/req/core/task")).unwrap().path;
    let tip = f.git.read_ref(branch).unwrap();
    let snap = wuji_types::snap_ref("web", "other").unwrap();
    let before = f.git.read_ref(&snap).unwrap();
    let holder_tip = f.git.read_ref("refs/heads/req/core/task").unwrap();
    if unsaved { write(&target, "web/saved", b"unsaved work\n"); }
    if gone { fs::remove_dir_all(&f.request).unwrap(); }
    let report = json::check(f.command(&f.repo.path, &["--json", "--actor", "harness", "folder", "remove", target.to_str().unwrap(), "--drop"]), "folder", 3, "refused");
    let lines = report.strings("lines");
    if unsaved { assert_eq!(lines.first().unwrap(), "the snapshot ref moved as the work was saved first"); }
    assert!(lines.contains(&format!("web/other is a partner of {}", holder.display())));
    assert_eq!(lines.last().unwrap(), if unsaved { "nothing else changed" } else { "nothing changed" });
    assert_eq!(report.strings("partner_of"), &[holder.to_string_lossy().into_owned()]);
    assert_eq!(report.text("owner"), format!("the folders holding web/other as a partner: {}", holder.display()));
    if gone {
        assert!(report.text("next").contains(&format!("ccwuji folder remove {} --drop", holder.display())));
        assert!(!report.text("next").contains("release"));
    } else {
        assert!(report.text("next").contains(&format!("ccwuji folder release {}", holder.display())));
    }
    assert_eq!(f.git.read_ref("refs/heads/req/core/task").unwrap(), holder_tip);
    assert_eq!(f.git.read_ref(branch).unwrap(), tip);
    let after = f.git.read_ref(&snap).unwrap();
    if unsaved { assert_ne!(after, before); } else { assert_eq!(after, before); }
    assert_eq!(fs::read(target.join("web/saved")).unwrap(), if unsaved { b"unsaved work\n".as_slice() } else { b"partner work\n".as_slice() });
    assert_eq!(f.request.exists(), !gone);
    assert!(f.git.worktree_list().unwrap().iter().any(|w| w.path == holder));
    assert!(f.git.list_refs("refs/wuji/dropped/").unwrap().is_empty());
}

#[test]
fn drop_partner_of_present_saved_holder() { partner_drop(false, false); }
#[test]
fn drop_partner_of_present_unsaved_snapshot_moves() { partner_drop(true, false); }
#[test]
fn drop_partner_of_gone_holder() { partner_drop(false, true); }
