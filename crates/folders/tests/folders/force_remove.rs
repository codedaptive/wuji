// codechi:test zit
use super::maintenance_support::{caller, records, refs, Removal, ACTOR, BRANCH, SNAP};
use super::set_aside::gone;
use crate::support::{commit, folder_log, set_ref, write};
use folders::Dropped;
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};
use wuji_types::{Oid, OpPhase};

fn save_snapshot(m: &Removal, tip: &Oid) -> Oid {
    let tree = m.local.snapshot_tree_excluding(tip, &[]).unwrap();
    let snap = m.f.git.commit_tree(&tree, std::slice::from_ref(tip), "snapshot", None, None).unwrap();
    set_ref(m.f.git, SNAP, None, &snap);
    snap
}

#[test]
fn remove_content_force_unsaved_unjoined_keeps_branch_and_snapshot() {
    let m = Removal::new();
    write(&m.f, &m.folder, "kit/zone/file", b"committed request work\n");
    let tip = commit(&m.f, &m.folder, "unjoined request");
    write(&m.f, &m.folder, "kit/zone/unsaved", b"unsaved work\n");
    let snap = save_snapshot(&m, &tip);
    let (dropped, aside) = caller(&m.f, || folders::force_remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, false, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    let Dropped::Kept { branch: Some(branch), snapshot: Some(snapshot) } = dropped else {
        panic!("force must keep branch and snapshot");
    };
    assert!(branch.starts_with("refs/wuji/dropped/red/one/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(snapshot, format!("{}/snapshot", branch.strip_suffix("/branch").unwrap()));
    let kept: Vec<_> = refs(m.f.git).into_keys()
        .filter(|name| name.starts_with("refs/wuji/dropped/red/one/"))
        .collect();
    assert_eq!(kept, vec![branch.clone(), snapshot.clone()]);
    assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(tip));
    assert_eq!(m.f.git.read_ref(&snapshot).unwrap(), Some(snap.clone()));
    let kept_tree = m.f.git.tree_of(&snap).unwrap();
    let unsaved = m.f.git.tree_entry(&kept_tree, Path::new("kit/zone/unsaved")).unwrap().unwrap();
    assert_eq!(m.f.git.object_bytes(&[unsaved]).unwrap(), vec![b"unsaved work\n".to_vec()]);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert!(gone(&m.f, &m.folder));
    assert_eq!(aside.len(), 1);
    assert!(!gone(&m.f, &aside[0].path.join("kit/zone/unsaved")));
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
    assert!(gone(&m.f, &aside[0].path));
    assert!(gone(&m.f, &aside[0].file));
}

fn force_keeps_snapshot(gone_folder: bool, branch_present: bool, snapshot_present: bool) {
    let m = Removal::new();
    if snapshot_present { m.snapshot(); }
    if !branch_present {
        set_ref(m.f.git, BRANCH, Some(&m.f.head), &Oid::parse(&"0".repeat(40)).unwrap());
    }
    if gone_folder { m.f.files.remove_tree(&m.folder).unwrap(); }
    let (dropped, aside) = caller(&m.f, || folders::force_remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, true, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    if snapshot_present {
        let op = records(&m.f).into_iter().find(|r| r.kind == "folder-drop" && r.phase == OpPhase::Intent).unwrap();
        let prefix = format!("refs/wuji/dropped/red/one/{}", op.op_id);
        let branch = branch_present.then(|| format!("{prefix}/branch"));
        let snapshot = format!("{prefix}/snapshot");
        assert_eq!(dropped, Dropped::Kept { branch: branch.clone(), snapshot: Some(snapshot.clone()) });
        if let Some(branch) = branch { assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(m.f.head.clone())); }
        assert_eq!(m.f.git.read_ref(&snapshot).unwrap(), Some(m.f.head.clone()));
    } else {
        assert_eq!(dropped, Dropped::Nothing);
    }
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
}

macro_rules! force_rows {
    ($($name:ident: $gone:expr, $branch:expr, $snapshot:expr;)*) => {$ (
        #[test]
        fn $name() { force_keeps_snapshot($gone, $branch, $snapshot); }
    )*};
}
force_rows! {
    ff_fs_force_present_branch_snapshot: false, true, true;
    ff_fs_force_gone_branch_snapshot: true, true, true;
    ff_fs_force_present_snapshot_without_branch: false, false, true;
    ff_fs_force_without_branch_or_snapshot: false, false, false;
}

#[test]
fn remove_content_force_through_symlinked_parent() {
    let m = Removal::new();
    let link = m.f.top.join("parent-link");
    m.f.files.make_link(&m.f.top, &link);
    let (dropped, aside) = caller(&m.f, || folders::force_remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &link.join("removable"), true, ACTOR, crate::FOLDERS_WAIT)).unwrap();
    let Dropped::Kept { branch: Some(branch), snapshot: None } = dropped else {
        panic!("force must keep the branch");
    };
    assert!(branch.starts_with("refs/wuji/dropped/red/one/"));
    assert!(branch.ends_with("/branch"));
    assert_eq!(m.f.git.read_ref(&branch).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert!(gone(&m.f, &m.folder));
    assert_eq!(aside.len(), 1);
    assert!(folders::finish_set_aside(&*m.f.files, &aside).is_empty());
    assert!(gone(&m.f, &aside[0].path));
}
