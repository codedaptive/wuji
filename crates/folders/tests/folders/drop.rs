// codechi:test zit
use super::attempt_support::worktrees;
use super::maintenance_support::{caller, observe, records, refs, Removal, ACTOR, BRANCH, SNAP};
use crate::support::{commit, commit_paths, folder_log, set_ref, setup, write};
use crate::FOLDERS_WAIT;
use folders::{Dropped, RecordedBase, RequestPartner};
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{Oid, OpPhase};

fn unjoined(m: &Removal) -> Oid {
    write(&m.f, &m.folder, "kit/zone/file", b"request work\n");
    commit(&m.f, &m.folder, "request work")
}

pub(super) fn snapshot(m: &Removal, tip: &Oid) -> Oid {
    let tree = m.local.snapshot_tree_excluding(tip, &[]).unwrap();
    let snap = m.local.commit_tree(&tree, std::slice::from_ref(tip), "snapshot", None, None).unwrap();
    set_ref(m.f.git, SNAP, m.f.git.read_ref(SNAP).unwrap().as_ref(), &snap);
    snap
}

fn assert_snapshot(m: &Removal, snap: &Oid, path: &str, bytes: &[u8]) {
    let blob = m.f.git.tree_entry(snap, Path::new(path)).unwrap().unwrap();
    assert_eq!(m.f.git.object_bytes(&[blob]).unwrap(), [bytes]);
}

fn drop_folder(m: &Removal, saved: bool) -> (Dropped, Vec<folders::SetAside>) {
    caller(&m.f, || folders::drop_request_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, saved, &[], None, &|_| false, ACTOR, crate::FOLDERS_WAIT)).unwrap()
}

fn assert_kept(m: &Removal, dropped: Dropped, branch: Option<&Oid>, snap: Option<&Oid>) {
    let op = records(&m.f).into_iter().find(|r| r.kind == "folder-drop" && r.phase == OpPhase::Intent).unwrap();
    let prefix = format!("refs/wuji/dropped/red/one/{}", op.op_id);
    let branch_name = branch.map(|_| format!("{prefix}/branch"));
    let snapshot_name = snap.map(|_| format!("{prefix}/snapshot"));
    assert_eq!(dropped, Dropped::Kept { branch: branch_name.clone(), snapshot: snapshot_name.clone() });
    let expected = [branch_name.as_ref(), snapshot_name.as_ref()].into_iter().flatten().cloned().collect::<Vec<_>>();
    let actual = refs(m.f.git).keys().filter(|name| name.starts_with("refs/wuji/dropped/")).cloned().collect::<Vec<_>>();
    assert_eq!(actual, expected);
    if let (Some(name), Some(tip)) = (branch_name, branch) { assert_eq!(m.f.git.read_ref(&name).unwrap(), Some(tip.clone())); }
    if let (Some(name), Some(tip)) = (snapshot_name, snap) { assert_eq!(m.f.git.read_ref(&name).unwrap(), Some(tip.clone())); }
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(!m.f.git.worktree_list().unwrap().iter().any(|w| w.path == m.folder));
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
}

fn finish(m: &Removal, aside: &[folders::SetAside]) {
    assert_eq!(aside.len(), 1);
    assert!(m.f.files.entry(&aside[0].path).unwrap().is_some());
    assert!(folders::finish_set_aside(&*m.f.files, aside).is_empty());
    assert!(m.f.files.entry(&aside[0].path).unwrap().is_none());
    assert!(m.f.files.entry(&aside[0].file).unwrap().is_none());
}

#[test]
fn unjoined_saved_drop_keeps_branch_and_finishes_files() {
    let m = Removal::new();
    let tip = unjoined(&m);
    m.snapshot();
    let (dropped, aside) = drop_folder(&m, true);
    assert_kept(&m, dropped, Some(&tip), None);
    assert_eq!(m.f.files.read(&aside[0].path.join("kit/zone/file")).unwrap().unwrap(), b"request work\n");
    finish(&m, &aside);
}

#[test]
fn unsaved_drop_keeps_snapshot_and_unjoined_branch() {
    let m = Removal::new();
    let tip = unjoined(&m);
    write(&m.f, &m.folder, "kit/zone/file", b"unsaved work\n");
    let snap = snapshot(&m, &tip);
    assert_snapshot(&m, &snap, "kit/zone/file", b"unsaved work\n");
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, Some(&tip), Some(&snap));
    finish(&m, &aside);
}

#[test]
fn remove_content_joined_saved_drop_keeps_branch() {
    let m = Removal::new();
    let tip = unjoined(&m);
    let zone = commit_paths(m.f.git, &m.f.head, &[("kit/zone/file", Some(b"request work\n"))], "squashed request");
    set_ref(m.f.git, "refs/heads/zone/red", Some(&m.f.head), &zone);
    m.snapshot();
    let (dropped, aside) = drop_folder(&m, true);
    assert_kept(&m, dropped, Some(&tip), None);
    finish(&m, &aside);
}

#[test]
fn noncontained_merge_joined_saved_drop_keeps_branch() {
    let m = Removal::new();
    let tip = unjoined(&m);
    let zone = commit_paths(m.f.git, &m.f.head, &[("kit/zone/file", Some(b"zone receipt\n"))], "zone receipt");
    set_ref(m.f.git, "refs/heads/zone/red", Some(&m.f.head), &zone);
    m.snapshot();
    let (dropped, aside) = caller(&m.f, || folders::drop_request_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, true, &[], None,
        &|path| path == std::path::Path::new("kit/zone/file"), ACTOR, crate::FOLDERS_WAIT)).unwrap();
    assert_kept(&m, dropped, Some(&tip), None);
    finish(&m, &aside);
}

#[test]
fn joined_saved_drop_keeps_nothing() {
    let m = Removal::new();
    m.snapshot();
    let (dropped, aside) = drop_folder(&m, true);
    assert_eq!(dropped, Dropped::Nothing);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(!refs(m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")));
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    finish(&m, &aside);
}

fn assert_partner_holder_prevents_drop(gone: bool) {
    let m = Removal::new();
    let tip = unjoined(&m);
    m.snapshot();
    let holder = m.f.top.join("holder");
    let base = RecordedBase { base: m.f.head.clone(), partners: vec![RequestPartner {
        zone: "red".into(), request: Some("one".into()), tip,
    }] };
    folders::make_request_folder_on_waiting(&setup(&m.f, &holder), folder_log!(m.f), "red", "two", &[
        "kit/zone".into()], &base, FOLDERS_WAIT).unwrap();
    let holder_listed = m.f.git.worktree_list().unwrap().into_iter()
        .find(|w| w.branch.as_deref() == Some("refs/heads/req/red/two")).unwrap().path;
    if gone { m.f.files.remove_tree(&holder).unwrap(); }
    let before = observe(&m);
    let before_worktrees = worktrees(m.f.git);
    let (dropped, aside) = drop_folder(&m, true);
    assert_eq!(dropped, Dropped::PartnerOf { folders: vec![holder_listed] });
    assert!(aside.is_empty());
    assert_eq!(observe(&m), before);
    assert_eq!(worktrees(m.f.git), before_worktrees);
    assert!(!refs(m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")));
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
    write(&m.f, &m.folder, "kit/zone/conflict", markers);
    m.f.files.write_whole(&m.git_dir.join("wuji-join.json"), b"{}\n").unwrap();
    let snap = snapshot(&m, &tip);
    assert_snapshot(&m, &snap, "kit/zone/conflict", markers);
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, Some(&tip), Some(&snap));
    assert_eq!(m.f.files.read(&aside[0].path.join("kit/zone/conflict")).unwrap().unwrap(), markers);
    finish(&m, &aside);
}

#[test]
fn gone_unjoined_drop_keeps_branch_and_differing_snapshot() {
    let m = Removal::new();
    let tip = unjoined(&m);
    m.snapshot();
    m.f.files.remove_tree(&m.folder).unwrap();
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, Some(&tip), Some(&m.f.head));
    assert!(aside.is_empty());
}

#[test]
fn gone_joined_drop_keeps_differing_snapshot() {
    let m = Removal::new();
    write(&m.f, &m.folder, "kit/zone/file", b"snapshot work\n");
    let snap = snapshot(&m, &m.f.head);
    m.f.files.remove_tree(&m.folder).unwrap();
    let (dropped, aside) = drop_folder(&m, false);
    assert_kept(&m, dropped, None, Some(&snap));
    assert!(aside.is_empty());
}

#[test]
fn gone_joined_drop_discards_equal_tree_snapshot() {
    let m = Removal::new();
    let snap = snapshot(&m, &m.f.head);
    assert_ne!(snap, m.f.head);
    assert_eq!(m.f.git.tree_of(&snap).unwrap(), m.f.git.tree_of(&m.f.head).unwrap());
    m.f.files.remove_tree(&m.folder).unwrap();
    let (dropped, aside) = drop_folder(&m, false);
    assert_eq!(dropped, Dropped::Nothing);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(!refs(m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")));
    assert!(aside.is_empty());
}

#[test]
fn gone_unjoined_drop_discards_equal_tree_snapshot() {
    let m = Removal::new();
    let tip = unjoined(&m);
    let snap = snapshot(&m, &tip);
    assert_ne!(snap, tip);
    assert_eq!(m.f.git.tree_of(&snap).unwrap(), m.f.git.tree_of(&tip).unwrap());
    m.f.files.remove_tree(&m.folder).unwrap();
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
        m.f.files.remove_tree(&m.folder).unwrap();
        let (dropped, aside) = drop_folder(&m, false);
        if joined {
            assert_eq!(dropped, Dropped::Nothing, "joined={joined}");
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None, "joined={joined}");
            assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None, "joined={joined}");
            assert!(!refs(m.f.git).keys().any(|name| name.starts_with("refs/wuji/dropped/")), "joined={joined}");
        } else {
            assert_kept(&m, dropped, tip.as_ref(), None);
        }
        assert!(aside.is_empty(), "joined={joined}");
    }
}

#[test]
fn zone_folder_drop_with_refused_file_leaves_everything_unchanged() {
    let m = Removal::new();
    let zone = m.f.top.join("standing-zone");
    folders::make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    let local = m.f.git.at(&zone);
    let git_dir = m.f.git.git_dir(&zone).unwrap();
    let zone_m = Removal { f: m.f, folder: zone, local, git_dir };
    let before = observe(&zone_m);
    let count = records(&zone_m.f).len();
    let worktrees = zone_m.f.git.worktree_list().unwrap();
    let error = caller(&zone_m.f, || folders::drop_request_set_aside(
        zone_m.f.git, folder_log!(zone_m.f), &*zone_m.f.files, &zone_m.folder, false, &[std::path::PathBuf::from("large-file")], Some(17),
        &|_| false, ACTOR, crate::FOLDERS_WAIT)).unwrap_err();
    assert_eq!(observe(&zone_m), before);
    assert_eq!(records(&zone_m.f).len(), count);
    assert_eq!(zone_m.f.git.worktree_list().unwrap(), worktrees);
    assert!(matches!(&error, folders::FolderError::ZoneFolder { path, zone } if path == &zone_m.folder && zone == "red"), "{error:?}");
}

#[test]
fn drop_accepts_staged_change_remove_refuses() {
    let m = Removal::new();
    write(&m.f, &m.folder, "kit/zone/file", b"staged work\n");
    let staged = m.local.snapshot_tree_excluding(&m.f.head, &[]).unwrap();
    m.local.set_index(&m.folder, &staged).unwrap();
    write(&m.f, &m.folder, "kit/zone/file", b"zone\n");
    assert_eq!(m.local.status_paths(&m.folder).unwrap().changed, [std::path::PathBuf::from("kit/zone/file")]);
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert!(m.remove_set_aside().is_err());
    assert!(m.f.files.entry(&m.folder).unwrap().is_some());
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    let (dropped, aside) = drop_folder(&m, true);
    assert_eq!(dropped, Dropped::Nothing);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    finish(&m, &aside);
}
