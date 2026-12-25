// codechi:test zit
use super::maintenance_support::{
    assert_delete_pair, caller, observe_folder, records, refs, removed_finished, ACTOR, ORIGIN,
};
use crate::support::{assert_branch_op, assert_ordinary, commit, commit_paths, folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::make::{read_checkout_record, read_folder_record};
use folders::make_checkout_folder_waiting;
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};
use wuji_types::{CheckoutRecord, ContentOn, Dropped, FolderError, Kept, Oid, OpPhase, OpResult, RefMove, Removed};

fn checkout_on(f: &Fixture, branch: &str) -> PathBuf {
    set_ref(f.git, "refs/heads/topic", None, &f.head);
    let path = f.top.join("checkout");
    make_checkout_folder_waiting(
        &setup(f, &path), folder_log!(f), "refs/heads/topic", branch, &["kit/zone".into()], &f.head, FOLDERS_WAIT,
    ).unwrap();
    path
}

fn remove(f: &Fixture, folder: &Path, saved: bool) -> Result<Removed, FolderError> {
    removed_finished(f, caller(f, || folders::remove_set_aside(
        f.git, folder_log!(f), &*f.files, folder, saved, &[], None, &|_: &Path| false, ORIGIN, ACTOR, FOLDERS_WAIT)))
}

#[test]
fn remove_set_aside_removes_a_checkout_its_branch_and_its_snapshot_ref_in_one_op() {
    let rows: [(&str, &str, Option<&str>, bool); 4] = [
        ("snapshot ref", "refs/heads/fix-a", Some("refs/wuji/checkout-snap/fix-a"), false),
        ("branch name with a slash", "refs/heads/fix/a", Some("refs/wuji/checkout-snap/fix/a"), false),
        ("no snapshot ref", "refs/heads/fix-a", None, false),
        ("folder gone", "refs/heads/fix-a", Some("refs/wuji/checkout-snap/fix-a"), true),
    ];
    for (case, branch, snap, gone) in rows {
        let f = Fixture::new();
        let path = checkout_on(&f, branch);
        let mut expected_refs = refs(f.git);
        expected_refs.remove(branch);
        if let Some(snap) = snap {
            set_ref(f.git, snap, None, &f.head);
        }
        if gone {
            f.files.remove_tree(&path).unwrap();
        }
        let start = records(&f).len();
        let removed = remove(&f, &path, true).unwrap();
        match (gone, &removed) {
            (false, Removed::Present { kept: None }) | (true, Removed::Gone { kept: None, .. }) => {}
            (_, other) => panic!("{case}: {other:?}"),
        }
        assert!(f.files.entry(&path).unwrap().is_none(), "{case}");
        assert!(f.git.worktree_list().unwrap().iter().all(|worktree| worktree.path != path), "{case}");
        assert_eq!(refs(f.git), expected_refs, "{case}");
        let deleted: Vec<&str> = std::iter::once(branch).chain(snap).collect();
        assert_delete_pair(&records(&f)[start..], "folder-remove", &deleted, &f.head);
    }
}

#[test]
fn remove_set_aside_refuses_a_checkout_whose_work_would_be_lost_without_changes() {
    for case in ["unsaved", "not in its parent", "parent gone"] {
        let f = Fixture::new();
        let path = checkout_on(&f, "refs/heads/fix-a");
        set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &f.head);
        match case {
            "not in its parent" => {
                write(&f, &path, "kit/zone/file", b"checkout work\n");
                commit(&f, &path, "checkout work");
            }
            "parent gone" => {
                set_ref(f.git, "refs/heads/topic", Some(&f.head), &Oid::parse(&"0".repeat(40)).unwrap());
            }
            _ => {}
        }
        let git_dir = f.git.git_dir(&path).unwrap();
        let before = observe_folder(&f, &path, &git_dir);
        match (case, remove(&f, &path, case != "unsaved").unwrap_err()) {
            ("unsaved", FolderError::NotRemovedUnsaved { path: named, refused, cap: None }) => {
                assert_eq!(named, path);
                assert!(refused.is_empty(), "{refused:?}");
            }
            ("not in its parent", FolderError::NotJoined { path: named, branch, zone_branch }) => {
                assert_eq!(named, path);
                assert_eq!(branch, "refs/heads/fix-a");
                assert_eq!(zone_branch, "refs/heads/topic");
            }
            ("parent gone", FolderError::ParentMissing { parent }) => assert_eq!(parent, "refs/heads/topic"),
            (case, error) => panic!("{case}: {error:?}"),
        }
        assert_eq!(observe_folder(&f, &path, &git_dir), before, "{case}");
    }
}

#[test]
fn force_remove_set_aside_keeps_an_unjoined_unsaved_checkouts_branch_and_snapshot_under_refs_wuji_kept() {
    let f = Fixture::new();
    let path = checkout_on(&f, "refs/heads/fix-a");
    let mut expected_refs = refs(f.git);
    expected_refs.remove("refs/heads/fix-a");
    write(&f, &path, "kit/zone/file", b"checkout work\n");
    let tip = commit(&f, &path, "checkout work");
    write(&f, &path, "kit/zone/unsaved", b"unsaved work\n");
    let local = f.git.at(&path);
    let tree = local.snapshot_tree_excluding(&tip, &[]).unwrap();
    let snapshot = local.commit_tree(&tree, std::slice::from_ref(&tip), "snapshot", None, None).unwrap();
    assert_ne!(tip, snapshot);
    set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &snapshot);
    let start = records(&f).len();
    let (dropped, aside) = caller(&f, || folders::force_remove_set_aside(
        f.git, folder_log!(f), &*f.files, &path, ACTOR, FOLDERS_WAIT)).unwrap();
    let log = records(&f);
    let op = log[start..].iter().find(|r| r.kind == "folder-drop" && r.phase == OpPhase::Intent).unwrap();
    let branch = format!("refs/wuji/kept/fix-a/{}/branch", op.op_id);
    let snap = format!("refs/wuji/kept/fix-a/{}/snapshot", op.op_id);
    assert_eq!(dropped, Dropped::Kept { branch: Some(branch.clone()), snapshot: Some(snap.clone()) });
    expected_refs.insert(branch.clone(), tip.clone());
    expected_refs.insert(snap.clone(), snapshot.clone());
    assert!(folders::finish_set_aside(&*f.files, &aside).is_empty());
    assert!(f.files.entry(&path).unwrap().is_none());
    assert!(f.git.worktree_list().unwrap().iter().all(|worktree| worktree.path != path));
    assert_eq!(refs(f.git), expected_refs);
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    let moves = vec![
        RefMove { refname: branch, old: None, new: tip.clone() },
        RefMove { refname: snap, old: None, new: snapshot.clone() },
        RefMove { refname: "refs/heads/fix-a".into(), old: Some(tip), new: zero.clone() },
        RefMove { refname: "refs/wuji/checkout-snap/fix-a".into(), old: Some(snapshot), new: zero },
    ];
    assert_eq!(log[start..].len(), 2);
    assert_eq!(log[start].phase, OpPhase::Intent);
    assert_eq!(log[start].result, None);
    assert_eq!(log[start + 1].phase, OpPhase::Done);
    assert_eq!(log[start + 1].result, Some(OpResult::Moved));
    for record in &log[start..] {
        assert_eq!(record.kind, "folder-drop");
        assert_eq!(record.actor, ACTOR);
        assert_eq!(record.op_id, op.op_id);
        assert_eq!(record.moves, moves);
    }
}

#[test]
fn remove_set_aside_removes_a_checkout_its_parent_holds_by_content_and_keeps_its_tip_under_refs_wuji_kept() {
    let f = Fixture::new();
    let path = checkout_on(&f, "refs/heads/fix-a");
    write(&f, &path, "kit/zone/file", b"checkout work\n");
    let tip = commit(&f, &path, "checkout work");
    set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &tip);
    let parent = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"checkout work\n"))], "parent work");
    assert_ne!(parent, tip);
    set_ref(f.git, "refs/heads/topic", Some(&f.head), &parent);
    let mut expected_refs = refs(f.git);
    expected_refs.remove("refs/heads/fix-a");
    expected_refs.remove("refs/wuji/checkout-snap/fix-a");
    let start = records(&f).len();
    let result = remove(&f, &path, true);
    assert!(result.is_ok(), "content-held checkout must be removed: {result:?}");
    let removed = result.unwrap();
    let log = records(&f);
    let op = log[start..].iter().find(|r| r.kind == "folder-remove" && r.phase == OpPhase::Intent).unwrap();
    let branch = format!("refs/wuji/kept/fix-a/{}/branch", op.op_id);
    assert_eq!(removed, Removed::Present { kept: Some(Kept { ref_name: branch.clone(), on: ContentOn::Zone }) });
    expected_refs.insert(branch, tip);
    assert_eq!(refs(f.git), expected_refs);
    assert!(f.files.entry(&path).unwrap().is_none());
    assert!(f.git.worktree_list().unwrap().iter().all(|worktree| worktree.path != path));
}

#[test]
fn drop_request_set_aside_keeps_a_checkouts_tips_under_refs_wuji_kept() {
    for (case, unjoined, saved, on_parent_by_content) in [
        ("unjoined, saved", true, true, false),
        ("unjoined, unsaved", true, false, false),
        ("contained, saved", false, true, false),
        ("on the parent by content, saved", true, true, true),
    ] {
        let f = Fixture::new();
        let path = checkout_on(&f, "refs/heads/fix-a");
        let mut expected_refs = refs(f.git);
        expected_refs.remove("refs/heads/fix-a");
        let tip = if unjoined {
            write(&f, &path, "kit/zone/file", b"checkout work\n");
            commit(&f, &path, "checkout work")
        } else {
            f.head.clone()
        };
        if on_parent_by_content {
            let parent = commit_paths(f.git, &f.head, &[("kit/zone/file", Some(b"checkout work\n"))], "parent work");
            assert_ne!(parent, tip, "{case}");
            set_ref(f.git, "refs/heads/topic", Some(&f.head), &parent);
            expected_refs.insert("refs/heads/topic".into(), parent);
        }
        let snapshot = if saved {
            tip.clone()
        } else {
            write(&f, &path, "kit/zone/unsaved", b"unsaved work\n");
            let local = f.git.at(&path);
            let tree = local.snapshot_tree_excluding(&tip, &[]).unwrap();
            local.commit_tree(&tree, std::slice::from_ref(&tip), "snapshot", None, None).unwrap()
        };
        set_ref(f.git, "refs/wuji/checkout-snap/fix-a", None, &snapshot);
        let start = records(&f).len();
        let result = caller(&f, || folders::drop_request_set_aside(
            f.git, folder_log!(f), &*f.files, &path, saved, &[], None, &|_: &Path| false, ACTOR, FOLDERS_WAIT));
        assert!(result.is_ok(), "{case}: {result:?}");
        let (dropped, aside) = result.unwrap();
        let log = records(&f);
        let op = log[start..].iter().find(|r| r.kind == "folder-drop" && r.phase == OpPhase::Intent).unwrap();
        let prefix = format!("refs/wuji/kept/fix-a/{}", op.op_id);
        let branch = unjoined.then(|| format!("{prefix}/branch"));
        let snap = (!saved).then(|| format!("{prefix}/snapshot"));
        let expected = if unjoined {
            Dropped::Kept { branch: branch.clone(), snapshot: snap.clone() }
        } else {
            Dropped::Nothing
        };
        assert_eq!(dropped, expected, "{case}");
        if let Some(branch) = branch { expected_refs.insert(branch, tip); }
        if let Some(snap) = snap { expected_refs.insert(snap, snapshot); }
        assert_eq!(refs(f.git), expected_refs, "{case}");
        assert!(refs(f.git).keys().all(|name| !name.starts_with("refs/wuji/dropped/")), "{case}");
        assert_eq!(aside.len(), 1, "{case}");
        assert!(f.files.entry(&aside[0].path).unwrap().is_some(), "{case}");
        assert!(folders::finish_set_aside(&*f.files, &aside).is_empty(), "{case}");
        assert!(f.files.entry(&aside[0].path).unwrap().is_none(), "{case}");
        assert!(f.files.entry(&aside[0].file).unwrap().is_none(), "{case}");
        assert!(f.files.entry(&path).unwrap().is_none(), "{case}");
        assert!(f.git.worktree_list().unwrap().iter().all(|worktree| worktree.path != path), "{case}");
    }
}

#[test]
fn make_checkout_folder_is_sparse_to_its_paths_on_its_own_branch_and_leaves_the_parent() {
    let f = Fixture::new();
    set_ref(f.git, "refs/heads/topic", None, &f.head);
    let path = f.top.join("checkout");
    let record = make_checkout_folder_waiting(
        &setup(&f, &path), folder_log!(f), "refs/heads/topic", "refs/heads/fix-a", &["kit/zone".into()], &f.head,
        FOLDERS_WAIT,
    ).unwrap();
    let expected = CheckoutRecord {
        branch: "refs/heads/fix-a".into(),
        parent: "refs/heads/topic".into(),
        base: f.head.clone(),
        paths: vec!["kit/zone".into()],
        actor: "folder-integration-caller".into(),
    };
    assert_eq!(record, expected);
    assert_ordinary(&f, &path, "fix-a", &f.head, &["kit/zone"]);
    assert!(f.files.entry(&path.join("kit/dependency")).unwrap().is_none());
    let log = f.log.read_op_log().unwrap();
    assert_branch_op(&log.records, "fix-a", &f.head);
    assert_eq!(f.git.read_ref("refs/heads/topic").unwrap(), Some(f.head.clone()));
    let git_dir = f.git.git_dir(&path).unwrap();
    assert_eq!(read_checkout_record(&*f.files, &git_dir).unwrap(), Some(expected));
    assert_eq!(read_folder_record(&*f.files, &git_dir).unwrap(), None);
}

#[test]
fn make_checkout_folder_refuses_an_existing_branch_and_a_missing_parent_before_writing() {
    for (existing_branch, parent) in [(true, "refs/heads/topic"), (false, "refs/heads/gone")] {
        let f = Fixture::new();
        set_ref(f.git, "refs/heads/topic", None, &f.head);
        if existing_branch {
            set_ref(f.git, "refs/heads/fix-a", None, &f.head);
        }
        let path = f.top.join("not-made");
        let error = make_checkout_folder_waiting(
            &setup(&f, &path), folder_log!(f), parent, "refs/heads/fix-a", &["kit/zone".into()], &f.head, FOLDERS_WAIT,
        ).unwrap_err();
        match (existing_branch, error) {
            (true, FolderError::BranchExists { branch }) => assert_eq!(branch, "refs/heads/fix-a"),
            (false, FolderError::ParentMissing { parent }) => assert_eq!(parent, "refs/heads/gone"),
            (case, error) => panic!("existing_branch={case}: {error:?}"),
        }
        assert!(f.files.entry(&path).unwrap().is_none(), "existing_branch={existing_branch}");
        assert!(f.git.worktree_list().unwrap().iter().all(|worktree| worktree.path != path));
        assert_eq!(
            f.git.read_ref("refs/heads/fix-a").unwrap(),
            if existing_branch { Some(f.head.clone()) } else { None },
        );
    }
}
