// codechi:test zit
//! Request drops against real worktrees, refs and the folders oplog.
use super::attempt_support::{oid, worktrees};
use super::maintenance_support::{caller, observe, records, refs, Removal, ACTOR, BRANCH, SNAP};
#[cfg(unix)]
use super::maintenance_support::non_utf8_commit;
use crate::support::{run, setup, write};
use crate::FOLDERS_WAIT;
use folders::{Dropped, RecordedBase, RequestPartner};
use gitio::Oid;
use std::fs;

fn unjoined(m: &Removal) -> Oid {
    write(&m.folder, "kit/zone/file", b"request work\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request work"]);
    m.f.git.read_ref(BRANCH).unwrap().unwrap()
}

pub(super) fn snapshot(m: &Removal, tip: &Oid) -> Oid {
    run(&m.local, &["add", "-A"]);
    let tree = oid(run(&m.local, &["write-tree"]));
    run(&m.local, &["reset", "-q"]);
    let snap = oid(run(&m.f.git, &["commit-tree", tree.as_str(), "-p", tip.as_str(), "-m", "snapshot"]));
    run(&m.f.git, &["update-ref", SNAP, snap.as_str()]);
    snap
}

fn drop_folder(m: &Removal, saved: bool) -> (Dropped, Vec<folders::SetAside>) {
    caller(&m.f.git, &m.f.common, || folders::drop_request_set_aside(
        &m.f.git, &m.folder, saved, &[], None, &|_| false, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap()
}

fn assert_kept(m: &Removal, dropped: Dropped, branch: Option<&Oid>, snap: Option<&Oid>) {
    let op = records(&m.f).into_iter().find(|r| r.kind == "folder-drop" && r.phase == oplog::OpPhase::Intent).unwrap();
    let prefix = format!("refs/wuji/dropped/red/one/{}", op.op_id);
    let branch_name = branch.map(|_| format!("{prefix}/branch"));
    let snapshot_name = snap.map(|_| format!("{prefix}/snapshot"));
    assert_eq!(dropped, Dropped::Kept { branch: branch_name.clone(), snapshot: snapshot_name.clone() });
    let expected = [branch_name.as_ref(), snapshot_name.as_ref()].into_iter().flatten().cloned().collect::<Vec<_>>();
    let actual = refs(&m.f.git).keys().filter(|name| name.starts_with("refs/wuji/dropped/")).cloned().collect::<Vec<_>>();
    assert_eq!(actual, expected);
    if let (Some(name), Some(tip)) = (branch_name, branch) { assert_eq!(m.f.git.read_ref(&name).unwrap(), Some(tip.clone())); }
    if let (Some(name), Some(tip)) = (snapshot_name, snap) { assert_eq!(m.f.git.read_ref(&name).unwrap(), Some(tip.clone())); }
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(!m.f.git.worktree_list().unwrap().iter().any(|w| w.path == m.folder));
    assert!(!m.folder.exists());
}

fn finish(aside: &[folders::SetAside]) {
    assert_eq!(aside.len(), 1);
    assert!(aside[0].path.exists());
    assert!(folders::finish_set_aside(aside).is_empty());
    assert!(!aside[0].path.exists());
    assert!(!aside[0].file.exists());
}

#[test]
fn unjoined_saved_drop_keeps_branch_and_finishes_files() {
    let m = Removal::new();
    let tip = unjoined(&m);
    m.snapshot();
    let (dropped, aside) = drop_folder(&m, true);
    assert_kept(&m, dropped, Some(&tip), None);
    assert_eq!(fs::read(aside[0].path.join("kit/zone/file")).unwrap(), b"request work\n");
    finish(&aside);
}

#[test]
fn unsaved_drop_keeps_snapshot_and_unjoined_branch() {
    let m = Removal::new();
    let tip = unjoined(&m);
    write(&m.folder, "kit/zone/file", b"unsaved work\n");
    let snap = snapshot(&m, &tip);
    assert_eq!(run(&m.f.git, &["show", &format!("{}:kit/zone/file", snap)]), b"unsaved work\n");
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, Some(&tip), Some(&snap));
    finish(&aside);
}

#[test]
fn remove_content_joined_saved_drop_keeps_branch() {
    let m = Removal::new();
    let tip = unjoined(&m);
    run(&m.f.git, &["checkout", "zone/red"]);
    write(&m.f.repo.path, "kit/zone/file", b"request work\n");
    run(&m.f.git, &["add", "kit/zone/file"]);
    run(&m.f.git, &["commit", "-m", "squashed request"]);
    m.snapshot();
    let (dropped, aside) = drop_folder(&m, true);
    assert_kept(&m, dropped, Some(&tip), None);
    finish(&aside);
}

#[test]
fn noncontained_merge_joined_saved_drop_keeps_branch() {
    let m = Removal::new();
    let tip = unjoined(&m);
    run(&m.f.git, &["checkout", "zone/red"]);
    write(&m.f.repo.path, "kit/zone/file", b"zone receipt\n");
    run(&m.f.git, &["add", "kit/zone/file"]);
    run(&m.f.git, &["commit", "-m", "zone receipt"]);
    m.snapshot();
    let (dropped, aside) = caller(&m.f.git, &m.f.common, || folders::drop_request_set_aside(
        &m.f.git, &m.folder, true, &[], None,
        &|path| path == std::path::Path::new("kit/zone/file"), ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap();
    assert_kept(&m, dropped, Some(&tip), None);
    finish(&aside);
}

#[test]
fn joined_saved_drop_keeps_nothing() {
    let m = Removal::new();
    m.snapshot();
    let (dropped, aside) = drop_folder(&m, true);
    assert_eq!(dropped, Dropped::Nothing);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(!refs(&m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")));
    assert!(!m.folder.exists());
    finish(&aside);
}

fn assert_partner_holder_prevents_drop(gone: bool) {
    let m = Removal::new();
    let tip = unjoined(&m);
    m.snapshot();
    let holder = m.f.repo.path.join("holder");
    let base = RecordedBase { base: m.f.head.clone(), partners: vec![RequestPartner {
        zone: "red".into(), request: Some("one".into()), tip,
    }] };
    folders::make_request_folder_on_waiting(&setup(&m.f.git, &holder), "red", "two", &[
        "kit/zone".into()], &base, FOLDERS_WAIT).unwrap();
    let holder_listed = m.f.git.worktree_list().unwrap().into_iter()
        .find(|w| w.branch.as_deref() == Some("refs/heads/req/red/two")).unwrap().path;
    if gone { fs::remove_dir_all(&holder).unwrap(); }
    let before = observe(&m);
    let before_worktrees = worktrees(&m.f.git);
    let (dropped, aside) = drop_folder(&m, true);
    assert_eq!(dropped, Dropped::PartnerOf { folders: vec![holder_listed] });
    assert!(aside.is_empty());
    assert_eq!(observe(&m), before);
    assert_eq!(worktrees(&m.f.git), before_worktrees);
    assert!(!refs(&m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")));
}

#[test]
fn present_partner_holder_prevents_drop() { assert_partner_holder_prevents_drop(false); }

#[test]
fn gone_partner_holder_prevents_drop() { assert_partner_holder_prevents_drop(true); }

#[test]
fn paused_conflict_drop_keeps_marker_snapshot() {
    let m = Removal::new();
    let tip = unjoined(&m);
    let markers: &[u8] = b"<<<<<<< ours\nours\n=======\ntheirs\n>>>>>>> theirs\n";
    write(&m.folder, "kit/zone/conflict", markers);
    fs::write(m.git_dir.join("wuji-join.json"), b"{}\n").unwrap();
    let snap = snapshot(&m, &tip);
    assert_eq!(run(&m.f.git, &["show", &format!("{}:kit/zone/conflict", snap)]), markers);
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, Some(&tip), Some(&snap));
    assert_eq!(fs::read(aside[0].path.join("kit/zone/conflict")).unwrap(), markers);
    finish(&aside);
}

#[test]
fn gone_unjoined_drop_keeps_branch_and_differing_snapshot() {
    let m = Removal::new();
    let tip = unjoined(&m);
    m.snapshot();
    fs::remove_dir_all(&m.folder).unwrap();
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, Some(&tip), Some(&m.f.head));
    assert!(aside.is_empty());
}

#[test]
fn gone_joined_drop_keeps_differing_snapshot() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"snapshot work\n");
    let snap = snapshot(&m, &m.f.head);
    fs::remove_dir_all(&m.folder).unwrap();
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, None, Some(&snap));
    assert!(aside.is_empty());
}

#[test]
fn gone_joined_drop_discards_equal_tree_snapshot() {
    let m = Removal::new();
    let snap = snapshot(&m, &m.f.head);
    assert_ne!(snap, m.f.head);
    assert_eq!(run(&m.f.git, &["rev-parse", &format!("{snap}^{{tree}}")]),
        run(&m.f.git, &["rev-parse", &format!("{}^{{tree}}", m.f.head)]));
    fs::remove_dir_all(&m.folder).unwrap();
    let (dropped, aside) = drop_folder(&m, false);
    assert_eq!(dropped, Dropped::Nothing);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(!refs(&m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")));
    assert!(aside.is_empty());
}

#[cfg(unix)]
#[test]
fn gone_joined_drop_keeps_non_utf8_differing_snapshot() {
    let m = Removal::new();
    let tree = String::from_utf8(run(&m.f.git, &["rev-parse", "HEAD:kit"])).unwrap();
    let snap = non_utf8_commit(&m, &tree);
    run(&m.f.git, &["update-ref", SNAP, snap.as_str()]);
    fs::remove_dir_all(&m.folder).unwrap();
    let result = caller(&m.f.git, &m.f.common, || folders::drop_request_set_aside(
        &m.f.git, &m.folder, false, &[], None, &|_| false, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT));
    assert!(result.is_ok(), "drop must keep the snapshot: {result:?}");
    let (dropped, aside) = result.unwrap();
    assert_kept(&m, dropped, None, Some(&snap));
    assert!(aside.is_empty());
}

#[cfg(unix)]
#[test]
fn gone_joined_drop_discards_non_utf8_equal_tree_snapshot() {
    let m = Removal::new();
    let tree = String::from_utf8(run(&m.f.git, &["rev-parse", "HEAD^{tree}"])).unwrap();
    let snap = non_utf8_commit(&m, &tree);
    run(&m.f.git, &["update-ref", SNAP, snap.as_str()]);
    fs::remove_dir_all(&m.folder).unwrap();
    let result = caller(&m.f.git, &m.f.common, || folders::drop_request_set_aside(
        &m.f.git, &m.folder, false, &[], None, &|_| false, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT));
    assert!(result.is_ok(), "drop must discard the equal-tree snapshot: {result:?}");
    let (dropped, aside) = result.unwrap();
    assert_eq!(dropped, Dropped::Nothing);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(!refs(&m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")));
    assert!(aside.is_empty());
}

#[test]
fn gone_unjoined_drop_discards_equal_tree_snapshot() {
    let m = Removal::new();
    let tip = unjoined(&m);
    let snap = snapshot(&m, &tip);
    assert_ne!(snap, tip);
    assert_eq!(run(&m.f.git, &["rev-parse", &format!("{snap}^{{tree}}")]),
        run(&m.f.git, &["rev-parse", &format!("{tip}^{{tree}}")]));
    fs::remove_dir_all(&m.folder).unwrap();
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, Some(&tip), None);
    assert!(aside.is_empty());
}

#[test]
fn gone_drop_without_snapshot_ref_keeps_only_an_unjoined_branch() {
    for joined in [true, false] {
        let m = Removal::new();
        let tip = if joined { None } else { Some(unjoined(&m)) };
        assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None, "joined={joined}");
        fs::remove_dir_all(&m.folder).unwrap();
        let (dropped, aside) = drop_folder(&m, false);
        if joined {
            assert_eq!(dropped, Dropped::Nothing, "joined={joined}");
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None, "joined={joined}");
            assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None, "joined={joined}");
            assert!(!refs(&m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")), "joined={joined}");
        } else {
            assert_kept(&m, dropped, tip.as_ref(), None);
        }
        assert!(aside.is_empty(), "joined={joined}");
    }
}

#[test]
fn zone_folder_drop_with_refused_file_leaves_everything_unchanged() {
    let m = Removal::new();
    let zone = m.f.repo.path.join("standing-zone");
    folders::make_zone_folder_waiting(&setup(&m.f.git, &zone), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    let local = gitio::Git::new(zone.clone());
    let git_dir = m.f.git.git_dir(&zone).unwrap();
    let zone_m = Removal { f: m.f, folder: zone, local, git_dir };
    let before = observe(&zone_m);
    let count = records(&zone_m.f).len();
    let worktrees = zone_m.f.git.worktree_list().unwrap();
    let error = caller(&zone_m.f.git, &zone_m.f.common, || folders::drop_request_set_aside(
        &zone_m.f.git, &zone_m.folder, false, &[std::path::PathBuf::from("large-file")], Some(17),
        &|_| false, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap_err();
    assert_eq!(observe(&zone_m), before);
    assert_eq!(records(&zone_m.f).len(), count);
    assert_eq!(zone_m.f.git.worktree_list().unwrap(), worktrees);
    assert!(matches!(&error, folders::FolderError::ZoneFolder { path, zone } if path == &zone_m.folder && zone == "red"), "{error:?}");
}

#[test]
fn drop_accepts_staged_change_remove_refuses() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"staged work\n");
    run(&m.local, &["add", "kit/zone/file"]);
    write(&m.folder, "kit/zone/file", b"zone\n");
    assert_eq!(run(&m.local, &["diff", "--cached", "--name-only"]), b"kit/zone/file\n");
    assert_eq!(fs::read(m.folder.join("kit/zone/file")).unwrap(), b"zone\n");
    assert!(m.remove_set_aside().is_err());
    assert!(m.folder.exists());
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    let (dropped, aside) = drop_folder(&m, true);
    assert_eq!(dropped, Dropped::Nothing);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert!(!m.folder.exists());
    finish(&aside);
}
