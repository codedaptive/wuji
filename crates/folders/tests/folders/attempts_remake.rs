// codechi:test zit
use super::attempt_support::{trysnap_ref, try_ref, Attempts, REQ_REF};
use super::maintenance_support::{records, ACTOR};
use crate::support::{commit, commit_paths, folder_log, set_ref, setup, write};
use crate::FOLDERS_WAIT;
use wuji_types::{FolderError, Oid, OpPhase, OpResult, Person, RefMove, RemakeStopped};
use std::{collections::BTreeMap, path::PathBuf};
use system_memory::Node;
use wuji_api::{GitFolder, GitObjects, GitRefs};

const CHANGE_ID: &str = "kkkkllllmmmmnnnnooooppppqqqqrrrr";

fn commit_with(a: &Attempts, k: u32, message: &str) -> Oid {
    let folder = a.folder(k);
    write(&a.f, &folder, &format!("kit/zone/attempt-{k}"), b"attempt work\n");
    commit(&a.f, &folder, message)
}

fn files(a: &Attempts) -> BTreeMap<PathBuf, Node> {
    let folder = a.folder(1);
    a.f.files.tree().into_iter().filter(|(path, _)| path.starts_with(&folder)).collect()
}

fn assert_remade_op(a: &Attempts, start: usize, k: u32, tip: &Oid) {
    let ops = records(&a.f);
    let ops = &ops[start..];
    assert_eq!(ops.len(), 2);
    assert_eq!(ops[0].phase, OpPhase::Intent);
    assert_eq!(ops[0].result, None);
    assert_eq!(ops[1].phase, OpPhase::Done);
    assert_eq!(ops[1].result, Some(OpResult::Moved));
    assert_eq!(ops[0].op_id, ops[1].op_id);
    for op in ops {
        assert_eq!(op.kind, "folder-branch");
        assert_eq!(op.actor, ACTOR);
        assert_eq!(op.moves, vec![RefMove { refname: try_ref(k), old: None, new: tip.clone() }]);
    }
}

#[test]
fn an_orphan_with_a_trysnap_is_remade_at_a_new_commit_with_its_tree_and_its_parents_trailers_files_untouched_in_one_op() {
    let a = Attempts::with(1);
    let message = format!("attempt work\n\nWuji-Change-Id: {CHANGE_ID}\nWuji-Request: one\nWuji-Zone: red");
    let parent = commit_with(&a, 1, &message);
    let earlier = a.trysnap(1, false);
    let snap = a.trysnap(1, true);
    assert_eq!(a.f.git.commit_info(&snap).unwrap().parents, [parent.clone(), earlier]);
    a.orphan(1);
    let tree = a.f.git.tree_of(&snap).unwrap();
    assert_ne!(tree, a.f.git.tree_of(&parent).unwrap());
    let before = files(&a);
    let start = records(&a.f).len();
    assert_eq!(a.remake().unwrap(), vec![a.folder(1)]);
    let remade = a.f.git.read_ref(&try_ref(1)).unwrap().unwrap();
    assert_ne!(remade, snap);
    let info = a.f.git.commit_info(&remade).unwrap();
    assert_eq!(info.tree, tree);
    assert_eq!(info.parents, [parent.clone()]);
    assert_eq!(info.message.trim_end(), format!(
        "one: attempt 1 re-made from its snapshot\n\nWuji-Change-Id: {CHANGE_ID}\nWuji-Request: one\nWuji-Zone: red"
    ));
    let saver = Person {
        name: "Snapshot Saver".into(), email: "saver@example.invalid".into(), date: Some("1700000000 +0000".into()),
    };
    assert_eq!(info.author, saver);
    assert_eq!(remade, a.f.git.commit_tree(&tree, &[parent], &info.message, Some(&saver), Some(&saver)).unwrap());
    assert_eq!(files(&a), before);
    assert_eq!(a.f.git.index_tree(&a.folder(1)).unwrap(), tree);
    let status = a.f.git.status_paths(&a.folder(1)).unwrap();
    assert!(status.changed.is_empty() && status.untracked.is_empty(), "{status:?}");
    assert_eq!(a.f.git.read_ref(&trysnap_ref(1)).unwrap(), Some(snap));
    assert_remade_op(&a, start, 1, &remade);
}

#[test]
fn a_parent_without_this_requests_trailers_gives_the_remade_commit_none() {
    let a = Attempts::with(2);
    commit_with(&a, 1, "attempt work");
    commit_with(&a, 2, &format!("attempt work\n\nWuji-Change-Id: {CHANGE_ID}\nWuji-Request: two\nWuji-Zone: red"));
    a.trysnap(1, true);
    a.trysnap(2, false);
    a.orphan(1);
    a.orphan(2);
    assert_eq!(a.remake().unwrap(), vec![a.folder(1), a.folder(2)]);
    for k in 1..=2 {
        let remade = a.f.git.read_ref(&try_ref(k)).unwrap().unwrap();
        assert_eq!(a.f.git.commit_info(&remade).unwrap().message.trim_end(), format!("one: attempt {k} re-made from its snapshot"), "attempt {k}");
    }
}

#[test]
fn a_remade_attempt_is_kept_like_any_other_and_the_request_branch_holds_no_snapshot_commit() {
    let a = Attempts::with(2);
    let head = a.f.head.clone();
    let parent = a.commit_in(1);
    let snap = a.trysnap(1, true);
    a.orphan(1);
    a.remake().unwrap();
    let remade = a.f.git.read_ref(&try_ref(1)).unwrap().unwrap();
    assert_eq!(a.keep_set_aside(a.f.git, 1, &[(2, true)]).unwrap(), (head.clone(), remade.clone()));
    assert_eq!(a.f.git.read_ref(REQ_REF).unwrap(), Some(remade.clone()));
    assert_eq!(a.f.git.commit_info(&remade).unwrap().parents, [parent.clone()]);
    assert_eq!(a.f.git.commit_info(&parent).unwrap().parents, [head]);
    assert_ne!(remade, snap);
}

#[test]
fn a_repeat_after_completion_returns_empty_and_logs_nothing() {
    let a = Attempts::with(1);
    a.trysnap(1, true);
    a.orphan(1);
    assert_eq!(a.remake().unwrap(), vec![a.folder(1)]);
    let before = a.state();
    let index_before = a.f.git.index_tree(&a.folder(1)).unwrap();
    assert_eq!(a.remake().unwrap(), Vec::<PathBuf>::new());
    assert_eq!(a.state(), before);
    assert_eq!(a.f.git.index_tree(&a.folder(1)).unwrap(), index_before);
}

#[test]
fn a_repeat_after_a_kill_before_the_op_remakes_it() {
    let a = Attempts::with(1);
    let snap = a.trysnap(1, true);
    a.orphan(1);
    let tree = a.f.git.tree_of(&snap).unwrap();
    a.f.git.set_index(&a.folder(1), &tree).unwrap();
    let start = records(&a.f).len();
    assert_eq!(a.remake().unwrap(), vec![a.folder(1)]);
    let remade = a.f.git.read_ref(&try_ref(1)).unwrap().unwrap();
    let info = a.f.git.commit_info(&remade).unwrap();
    assert_eq!(info.tree, tree);
    assert_eq!(info.parents, [a.f.head.clone()]);
    assert_eq!(a.f.git.index_tree(&a.folder(1)).unwrap(), tree);
    assert_remade_op(&a, start, 1, &remade);
}

#[test]
fn an_orphan_with_no_trysnap_or_a_parentless_one_is_orphan_without_snapshot_naming_them_with_nothing_changed() {
    let a = Attempts::with(3);
    a.trysnap(3, true);
    set_ref(a.f.git, &trysnap_ref(2), None, &a.f.head);
    for k in 1..=3 { a.orphan(k); }
    let before = a.state();
    let indexes = || [1, 2, 3].map(|k| a.f.git.index_tree(&a.folder(k)).unwrap());
    let original = indexes();
    match a.remake() {
        Err(RemakeStopped { remade, error: FolderError::OrphanWithoutSnapshot { paths } }) => {
            assert!(remade.is_empty());
            assert_eq!(paths, vec![a.folder(1), a.folder(2)]);
        }
        other => panic!("expected OrphanWithoutSnapshot, got {other:?}"),
    }
    assert_eq!(a.state(), before);
    assert_eq!(indexes(), original);
}

#[test]
fn no_orphans_returns_empty_with_nothing_changed() {
    let a = Attempts::with(2);
    a.trysnap(1, true);
    let before = a.state();
    assert_eq!(a.remake().unwrap(), Vec::<PathBuf>::new());
    assert_eq!(a.state(), before);
}

#[test]
fn the_cone_is_judged_by_the_snapshot_tree_and_not_by_the_orphans_index() {
    for (case, in_index, in_snapshot, cone) in [
        ("file in the index, folder in the snapshot", "late/item", "late/item/part", "late/item"),
        ("absent from the index, file in the snapshot", "late/other", "late/item", "late"),
    ] {
        let a = Attempts::new();
        folders::make_attempts_waiting(&setup(&a.f, &a.dir), folder_log!(a.f), "red", "one", &["late/item".into()], 1, FOLDERS_WAIT).unwrap();
        let folder = a.folder(1);
        assert_eq!(a.f.git.sparse_list(&folder).unwrap(), [PathBuf::from("late/item")], "{case}");
        let indexed = commit_paths(a.f.git, &a.f.head, &[(in_index, Some(b"indexed\n"))], "indexed");
        a.f.git.set_index(&folder, &a.f.git.tree_of(&indexed).unwrap()).unwrap();
        let snap = commit_paths(a.f.git, &a.f.head, &[(in_snapshot, Some(b"saved\n"))], "snapshot");
        set_ref(a.f.git, &trysnap_ref(1), None, &snap);
        a.orphan(1);
        assert_eq!(a.remake().unwrap(), vec![folder.clone()], "{case}");
        assert_eq!(a.f.git.sparse_list(&folder).unwrap(), [PathBuf::from(cone)], "{case}");
        assert_eq!(a.f.git.index_tree(&folder).unwrap(), a.f.git.tree_of(&snap).unwrap(), "{case}");
    }
}
