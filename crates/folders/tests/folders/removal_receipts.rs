// codechi:test zit
use super::attempt_support::worktrees;
use super::maintenance_support::{caller, observe, refs, removed_finished, Removal, ACTOR, BRANCH, ORIGIN};
use crate::support::{commit, commit_paths, folder_log, set_ref, write};
use wuji_types::{ContentOn, FolderError, Kept, Oid, Removed};
use std::path::Path;
use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs};

const ZONE: &str = "refs/heads/zone/red";
const RECEIPT: &str = "kit/zone/receipts/result";

fn rewritten(missing: bool) -> Removal {
    let m = Removal::new();
    write(&m.f, &m.folder, "kit/zone/file", b"request line\n");
    write(&m.f, &m.folder, RECEIPT, b"request receipt\n");
    if missing { write(&m.f, &m.folder, "kit/zone/only-request", b"request only\n"); }
    let request = commit(&m.f, &m.folder, "request work");
    let rewritten = commit_paths(m.f.git, &m.f.head, &[
        ("kit/zone/file", Some(b"request line\n")), (RECEIPT, Some(b"request receipt\n")),
    ], "rewritten zone");
    let zone = commit_paths(m.f.git, &rewritten, &[(RECEIPT, Some(b"later receipt\n"))], "later zone work");
    set_ref(m.f.git, ZONE, Some(&m.f.head), &zone);
    assert_eq!(m.f.git.merge_base(&zone, &request).unwrap(), Some(m.f.head.clone()));
    m
}

fn remove_ignoring_receipts(m: &Removal) -> Result<Removed, FolderError> {
    removed_finished(&m.f, caller(&m.f, || folders::remove_set_aside(
        m.f.git, folder_log!(m.f), &*m.f.files, &m.folder, true, &[], None,
        &|path: &Path| path.starts_with("kit/zone/receipts"), Some(ORIGIN), ACTOR, crate::FOLDERS_WAIT)))
}

fn kept_branches(m: &Removal) -> Vec<(String, Oid)> {
    refs(m.f.git).into_iter().filter(|(name, _)| name.starts_with("refs/wuji/dropped/red/one/")).collect()
}

#[test]
fn rewritten_zone_with_replaced_receipt_removes_present_or_gone_request() {
    for gone in [false, true] {
        let m = rewritten(false);
        let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
        if gone { m.f.files.remove_tree(&m.folder).unwrap(); }
        let removed = remove_ignoring_receipts(&m).unwrap();
        let kept_refs = kept_branches(&m);
        assert_eq!(kept_refs.len(), 1, "gone={gone}");
        assert!(kept_refs[0].0.ends_with("/branch"), "gone={gone}");
        assert_eq!(kept_refs[0].1, tip, "gone={gone}");
        let kept = Some(Kept { ref_name: kept_refs[0].0.clone(), on: ContentOn::Zone });
        if gone { assert!(matches!(removed, Removed::Gone { kept: actual, .. } if actual == kept), "gone={gone}"); }
        else { assert_eq!(removed, Removed::Present { kept }, "gone={gone}"); }
        assert!(m.f.files.entry(&m.folder).unwrap().is_none(), "gone={gone}");
        assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None, "gone={gone}");
        assert!(!m.f.git.worktree_list().unwrap().iter().any(|w| w.path == m.folder), "gone={gone}");
    }
}

#[test]
fn origin_content_precedes_zone_receipt_merge() {
    for (origin_holds, expected) in [(false, ContentOn::Zone), (true, ContentOn::Origin)] {
        let m = Removal::new();
        write(&m.f, &m.folder, "kit/zone/file", b"request line\n");
        write(&m.f, &m.folder, RECEIPT, b"request receipt\n");
        let tip = commit(&m.f, &m.folder, "request work");
        let zone = commit_paths(m.f.git, &m.f.head, &[
            ("kit/zone/file", Some(b"request line\n")), (RECEIPT, Some(b"later receipt\n")),
            ("kit/zone/unrelated", Some(b"zone work\n")),
        ], "rewritten zone");
        set_ref(m.f.git, ZONE, Some(&m.f.head), &zone);
        let before = observe(&m);
        assert!(matches!(m.remove_set_aside(Some(ORIGIN)), Err(FolderError::NotJoined { .. })));
        assert_eq!(observe(&m), before);
        if origin_holds {
            let tree = m.f.git.tree_of(&tip).unwrap();
            let origin = m.f.git.commit_tree(&tree, std::slice::from_ref(&m.f.head), "squashed request", None, None).unwrap();
            set_ref(m.f.git, ORIGIN, None, &origin);
        }
        let removed = remove_ignoring_receipts(&m).unwrap();
        let kept_refs = kept_branches(&m);
        assert_eq!(kept_refs.len(), 1, "origin_holds={origin_holds}");
        assert!(kept_refs[0].0.ends_with("/branch"), "origin_holds={origin_holds}");
        assert_eq!(kept_refs[0].1, tip, "origin_holds={origin_holds}");
        assert_eq!(removed, Removed::Present { kept: Some(Kept {
            ref_name: kept_refs[0].0.clone(), on: expected,
        }) }, "origin_holds={origin_holds}");
    }
}

#[test]
fn rewritten_zone_refuses_when_request_file_is_missing() {
    let m = rewritten(true);
    let before = observe(&m);
    let before_worktrees = worktrees(m.f.git);
    assert!(matches!(remove_ignoring_receipts(&m), Err(FolderError::NotJoined { .. })));
    assert_eq!(observe(&m), before);
    assert_eq!(worktrees(m.f.git), before_worktrees);
}
