// codechi:test zit
use super::maintenance_support::*;
use crate::support::{commit, commit_paths, folder_log, set_ref, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::record::record_path;
use folders::{make_request_folder_waiting, make_zone_folder_waiting};
use wuji_types::{
    ApplyOutcome, ContentOn, FolderError, GitError, Kept, Oid, Op, OpPhase, OpResult, OplogError, RecordedBase, RefMove,
    Removed,
};
use std::io;
use std::path::{Path, PathBuf};
use system_memory::Method;
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs, GitRepo, LogOps};

const ZONE: &str = "refs/heads/zone/red";
const NO_RECEIPTS: fn(&Path) -> bool = |_| false;

fn remove_at(f: &Fixture, folder: &Path, saved: bool, refused: &[PathBuf], cap: Option<u64>) -> Result<Removed, FolderError> {
    removed_finished(f, caller(f, || folders::remove_set_aside(
        f.git, folder_log!(f), &*f.files, folder, saved, refused, cap, &NO_RECEIPTS, Some(ORIGIN), ACTOR, FOLDERS_WAIT)))
}

fn not_joined(answer: &Result<Removed, FolderError>, folder: &Path) -> bool {
    matches!(answer, Err(FolderError::NotJoined { path, branch, zone_branch })
        if path == folder && branch == BRANCH && zone_branch == ZONE)
}

fn record_bytes(m: &Removal) -> Vec<u8> {
    m.f.files.read(&record_path(&m.git_dir)).unwrap().unwrap()
}

fn request_commits(m: &Removal) -> Oid {
    write(&m.f, &m.folder, "kit/zone/file", b"request first\n");
    commit(&m.f, &m.folder, "request first");
    write(&m.f, &m.folder, "kit/zone/file", b"request first\nrequest second\n");
    commit(&m.f, &m.folder, "request second")
}

fn request_work(m: &Removal) -> Oid {
    write(&m.f, &m.folder, "kit/zone/file", b"request work\n");
    commit(&m.f, &m.folder, "request work")
}

fn squashed_on_origin(m: &Removal, tip: &Oid) {
    let tree = m.f.git.tree_of(tip).unwrap();
    let origin = m.f.git.commit_tree(&tree, std::slice::from_ref(&m.f.head), "squashed request", None, None).unwrap();
    set_ref(m.f.git, ORIGIN, None, &origin);
}

fn recreate(m: &Removal, tip: &Oid, record: &[u8]) {
    set_ref(m.f.git, BRANCH, None, tip);
    m.f.git.worktree_add(&m.folder, tip, None).unwrap();
    m.f.git.put_on_branch(&m.folder, BRANCH, None).unwrap();
    m.f.git.worktree_fill(&m.folder).unwrap();
    m.f.files.write_whole(&record_path(&m.git_dir), record).unwrap();
}

fn detach(m: &Removal) {
    let record = record_bytes(m);
    m.f.git.worktree_remove(&m.folder, true).unwrap();
    m.f.git.worktree_add(&m.folder, &m.f.head, None).unwrap();
    m.f.git.worktree_fill(&m.folder).unwrap();
    m.f.files.write_whole(&record_path(&m.git_dir), &record).unwrap();
}

fn delete_ref(f: &Fixture, name: &str) {
    let old = f.git.read_ref(name).unwrap().unwrap();
    set_ref(f.git, name, Some(&old), &Oid::parse(&"0".repeat(40)).unwrap());
}

fn zone_removal(m: Removal, name: &str) -> Removal {
    let zone = m.f.top.join(name);
    make_zone_folder_waiting(&setup(&m.f, &zone), folder_log!(m.f), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    let local = m.f.git.at(&zone);
    let git_dir = m.f.git.git_dir(&zone).unwrap();
    Removal { f: m.f, folder: zone, local, git_dir }
}

fn assert_content_removed(m: &Removal, tip: &Oid, on: ContentOn) {
    let result = m.remove_set_aside(Some(ORIGIN)).unwrap();
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    let kept: Vec<_> = refs(m.f.git).into_iter()
        .filter(|(name, _)| name.starts_with("refs/wuji/dropped/red/one/"))
        .collect();
    assert_eq!(kept.len(), 1);
    assert!(kept[0].0.ends_with("/branch"));
    assert_eq!(&kept[0].1, tip);
    assert_eq!(result, Removed::Present { kept: Some(Kept { ref_name: kept[0].0.clone(), on }) });
}

#[test]
fn remove_content_patch_id_joined_keeps_tip_after_zone_rewrites_lines() {
    let m = Removal::new();
    let tip = request_commits(&m);
    let git = m.f.git;
    let unrelated = commit_paths(git, &m.f.head, &[("kit/zone/unrelated", Some(b"zone work\n"))], "zone work");
    let first = commit_paths(git, &unrelated, &[("kit/zone/file", Some(b"request first\n"))], "request first");
    let second = commit_paths(git, &first, &[("kit/zone/file", Some(b"request first\nrequest second\n"))], "request second");
    let rewrite = commit_paths(git, &second, &[("kit/zone/file", Some(b"zone rewrote first\nrequest second\n"))], "rewrite request line");
    set_ref(git, ZONE, Some(&m.f.head), &rewrite);
    m.snapshot();
    assert_content_removed(&m, &tip, ContentOn::Zone);
}

#[test]
fn remove_content_tree_joined_squashed_request_keeps_tip() {
    let m = Removal::new();
    let tip = request_commits(&m);
    let squashed = commit_paths(m.f.git, &m.f.head, &[("kit/zone/file", Some(b"request first\nrequest second\n"))], "squashed request");
    set_ref(m.f.git, ZONE, Some(&m.f.head), &squashed);
    m.snapshot();
    assert_content_removed(&m, &tip, ContentOn::Zone);
}

#[test]
fn noncontained_joined_on_both_prefers_zone() {
    let m = Removal::new();
    let tip = request_work(&m);
    let squashed = commit_paths(m.f.git, &m.f.head, &[("kit/zone/file", Some(b"request work\n"))], "squashed request");
    set_ref(m.f.git, ZONE, Some(&m.f.head), &squashed);
    set_ref(m.f.git, ORIGIN, None, &squashed);
    m.snapshot();
    assert_content_removed(&m, &tip, ContentOn::Zone);
}

#[test]
fn remove_content_joined_on_origin_only_keeps_tip() {
    let m = Removal::new();
    let tip = request_commits(&m);
    m.snapshot();
    let before = observe(&m);
    assert!(not_joined(&m.remove_set_aside(Some(ORIGIN)), &m.folder));
    assert_eq!(observe(&m), before);
    squashed_on_origin(&m, &tip);
    assert_content_removed(&m, &tip, ContentOn::Origin);
}

#[test]
fn remove_set_aside_with_no_origin_lets_the_zone_alone_decide() {
    for zone_contains in [false, true] {
        let m = Removal::new();
        let tip = request_work(&m);
        m.snapshot();
        squashed_on_origin(&m, &tip);
        if zone_contains {
            set_ref(m.f.git, ZONE, Some(&m.f.head), &tip);
            let mut expected_refs = refs(m.f.git);
            expected_refs.remove(BRANCH);
            expected_refs.remove(SNAP);
            assert_eq!(m.remove_set_aside(None).unwrap(), Removed::Present { kept: None }, "zone_contains={zone_contains}");
            assert!(m.f.files.entry(&m.folder).unwrap().is_none(), "zone_contains={zone_contains}");
            assert_eq!(refs(m.f.git), expected_refs, "zone_contains={zone_contains}");
        } else {
            let before = observe(&m);
            let answer = m.remove_set_aside(None);
            assert!(not_joined(&answer, &m.folder), "zone_contains={zone_contains}: {answer:?}");
            assert_eq!(observe(&m), before, "zone_contains={zone_contains}");
        }
    }
}

#[test]
fn own_commits_start_at_the_recorded_base_only_when_the_request_holds_it() {
    for request_holds_base in [true, false] {
        let m = Removal::new();
        let git = m.f.git;
        let (base, zone_parent) = if request_holds_base {
            write(&m.f, &m.folder, "kit/zone/earlier", b"earlier work\n");
            (commit(&m.f, &m.folder, "earlier work"), m.f.head.clone())
        } else {
            let later = commit_paths(git, &m.f.head, &[("kit/zone/later", Some(b"later work\n"))], "later zone work");
            (later.clone(), later)
        };
        let tip = request_commits(&m);
        let squashed = commit_paths(git, &zone_parent, &[("kit/zone/file", Some(b"request first\nrequest second\n"))], "squashed request");
        set_ref(git, ZONE, Some(&m.f.head), &squashed);
        folders::rewrite_request_base(git, &*m.f.files, &m.folder, &RecordedBase { base, partners: vec![] }).unwrap();
        assert_content_removed(&m, &tip, ContentOn::Zone);
    }
}

#[test]
fn unrelated_split_or_folder_content_refuses_as_not_joined_without_changes() {
    for case in ["no shared history", "patches split between zone and origin", "a folder on both sides"] {
        let m = Removal::new();
        let git = m.f.git;
        let tip = request_work(&m);
        match case {
            "no shared history" => {
                squashed_on_origin(&m, &tip);
                set_ref(git, ZONE, Some(&m.f.head), &git.read_ref(ORIGIN).unwrap().unwrap());
                let remade = git.commit_tree(&git.tree_of(&tip).unwrap(), &[], "remade as a root commit", None, None).unwrap();
                set_ref(git, BRANCH, Some(&tip), &remade);
            }
            "patches split between zone and origin" => {
                write(&m.f, &m.folder, "kit/zone/conflict", b"more request work\n");
                commit(&m.f, &m.folder, "more request work");
                let zone = commit_paths(git, &m.f.head, &[("kit/zone/file", Some(b"request work\n"))], "first part");
                let origin = commit_paths(git, &m.f.head, &[("kit/zone/conflict", Some(b"more request work\n"))], "second part");
                set_ref(git, ZONE, Some(&m.f.head), &zone);
                set_ref(git, ORIGIN, None, &origin);
            }
            _ => {
                m.f.files.remove_file(&m.folder.join("kit/zone/conflict")).unwrap();
                write(&m.f, &m.folder, "kit/zone/conflict/inner", b"inner\n");
                let tip = commit(&m.f, &m.folder, "request replaces a file by a folder");
                squashed_on_origin(&m, &tip);
            }
        }
        let before = observe(&m);
        let answer = m.remove_set_aside(Some(ORIGIN));
        assert!(not_joined(&answer, &m.folder), "{case}: {answer:?}");
        assert_eq!(observe(&m), before, "{case}");
    }
}

#[test]
fn completed_remove_again_is_not_a_folder_and_changes_nothing() {
    let m = Removal::new();
    m.snapshot();
    assert_eq!(m.remove_set_aside(Some(ORIGIN)).unwrap(), Removed::Present { kept: None });
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    let before_refs = refs(m.f.git);
    let before_log = records(&m.f);
    let worktrees = m.f.git.worktree_list().unwrap();
    assert!(worktrees.iter().all(|w| w.path != m.folder));
    assert!(matches!(m.remove_set_aside(Some(ORIGIN)), Err(FolderError::NotAFolder { path, .. }) if path == m.folder));
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(records(&m.f), before_log);
    assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
}

#[test]
fn contained_again_after_zone_rewrite_refuses_without_changes() {
    let m = Removal::new();
    let tip = request_work(&m);
    let record = record_bytes(&m);
    set_ref(m.f.git, ZONE, Some(&m.f.head), &tip);
    assert_eq!(m.remove_set_aside(Some(ORIGIN)).unwrap(), Removed::Present { kept: None });
    recreate(&m, &tip, &record);
    set_ref(m.f.git, ZONE, Some(&tip), &m.f.head);
    set_ref(m.f.git, ORIGIN, None, &m.f.head);
    let before = observe(&m);
    let worktrees = m.f.git.worktree_list().unwrap();
    assert!(not_joined(&m.remove_set_aside(Some(ORIGIN)), &m.folder));
    assert_eq!(observe(&m), before);
    assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
}

#[test]
fn repeat_whose_contained_branch_goes_meanwhile_answers_from_the_record_with_nothing_kept() {
    let m = Removal::new();
    let tip = request_work(&m);
    let record = record_bytes(&m);
    set_ref(m.f.git, ZONE, Some(&m.f.head), &tip);
    assert_eq!(m.remove_set_aside(Some(ORIGIN)).unwrap(), Removed::Present { kept: None });
    recreate(&m, &tip, &record);
    set_ref(m.f.git, ZONE, Some(&tip), &m.f.head);
    let before_log = records(&m.f);
    m.f.git.move_ref_before("read_ref", 1, BRANCH, None);
    assert_eq!(m.remove_set_aside(Some(ORIGIN)).unwrap(), Removed::Present { kept: None });
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(records(&m.f), before_log);
}

#[test]
fn noncontained_again_keeps_a_new_ref_on_origin() {
    let m = Removal::new();
    let tip = request_work(&m);
    let record = record_bytes(&m);
    squashed_on_origin(&m, &tip);
    let Removed::Present { kept: Some(first) } = m.remove_set_aside(Some(ORIGIN)).unwrap() else { panic!("expected first kept ref") };
    assert_eq!(first.on, ContentOn::Origin);
    recreate(&m, &tip, &record);
    let Removed::Present { kept: Some(second) } = m.remove_set_aside(Some(ORIGIN)).unwrap() else { panic!("expected second kept ref") };
    assert_eq!(second.on, ContentOn::Origin);
    assert_ne!(first.ref_name, second.ref_name);
    assert!(second.ref_name.starts_with("refs/wuji/dropped/red/one/"));
    assert!(second.ref_name.ends_with("/branch"));
    assert_eq!(m.f.git.read_ref(&first.ref_name).unwrap(), Some(tip.clone()));
    assert_eq!(m.f.git.read_ref(&second.ref_name).unwrap(), Some(tip));
}

#[test]
fn off_branch_with_a_done_remove_is_refused_without_changes() {
    let m = Removal::new();
    let other = m.f.top.join("other-request");
    make_request_folder_waiting(&setup(&m.f, &other), folder_log!(m.f), "red", "two", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let branch = "refs/heads/req/red/two";
    let tip = m.f.git.read_ref(branch).unwrap().unwrap();
    assert_eq!(remove_at(&m.f, &other, true, &[], None).unwrap(), Removed::Present { kept: None });
    assert!(records(&m.f).iter().any(|r| r.key == format!("folders:remove:{branch}@{tip}") && r.phase == OpPhase::Done));
    set_ref(m.f.git, branch, None, &tip);
    m.f.git.put_on_branch(&m.folder, branch, None).unwrap();
    let before = observe(&m);
    let worktrees = m.f.git.worktree_list().unwrap();
    assert!(matches!(m.remove_set_aside(Some(ORIGIN)), Err(FolderError::NotAFolder { path, .. }) if path == m.folder));
    assert_eq!(observe(&m), before);
    assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
}

#[test]
fn zone_folder_with_a_done_remove_is_refused_without_changes() {
    let m = Removal::new();
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    assert_eq!(m.remove_set_aside(Some(ORIGIN)).unwrap(), Removed::Present { kept: None });
    assert!(records(&m.f).iter().any(|r| r.key == format!("folders:remove:{BRANCH}@{tip}") && r.phase == OpPhase::Done));
    let zone_m = zone_removal(m, "standing-zone-repeat");
    set_ref(zone_m.f.git, BRANCH, None, &tip);
    zone_m.f.git.put_on_branch(&zone_m.folder, BRANCH, None).unwrap();
    let before = observe(&zone_m);
    let worktrees = zone_m.f.git.worktree_list().unwrap();
    assert!(matches!(zone_m.remove_set_aside(Some(ORIGIN)), Err(FolderError::ZoneFolder { path, zone })
        if path == zone_m.folder && zone == "red"));
    assert_eq!(observe(&zone_m), before);
    assert_eq!(zone_m.f.git.worktree_list().unwrap(), worktrees);
}

#[test]
fn corrupt_done_remove_refuses_zone_folder_before_reading_any_ref() {
    let m = zone_removal(Removal::new(), "standing-zone-corrupt");
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    m.f.git.put_on_branch(&m.folder, BRANCH, None).unwrap();
    let op = Op {
        op_id: "corrupt-remove".into(),
        key: format!("folders:remove:{BRANCH}@{tip}"),
        kind: "folders:remove".into(),
        actor: ACTOR.into(),
        reason: "remove folder".into(),
        at: 1,
        moves: vec![RefMove { refname: "refs/wuji/dropped/red/one/corrupt/branch".into(), old: None, new: tip.clone() }],
    };
    let values = vec![("kept.on".into(), "sideways".into())];
    let applied = m.f.log.apply_with_values(&op, &values).unwrap();
    assert!(matches!(applied.outcome, ApplyOutcome::Done(_)));
    assert_eq!(applied.values, values);
    let before = observe(&m);
    let worktrees = m.f.git.worktree_list().unwrap();
    m.f.git.fail_once("read_ref", GitError { args: vec![], code: Some(128), stderr: "fixture ref read refused\n".into() });
    let error = m.remove_set_aside(Some(ORIGIN)).unwrap_err();
    assert!(matches!(&error, FolderError::ZoneFolder { path, zone } if path == &m.folder && zone == "red"), "{error:?}");
    assert_eq!(observe(&m), before);
    assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
    assert!(m.f.git.read_ref(BRANCH).is_err());
}

#[test]
fn remove_request_replacing_a_file_by_a_folder_refuses_as_not_joined() {
    let m = Removal::new();
    m.snapshot();
    m.f.files.remove_file(&m.folder.join("kit/zone/conflict")).unwrap();
    write(&m.f, &m.folder, "kit/zone/conflict/inner", b"inner\n");
    commit(&m.f, &m.folder, "request replaces a file by a folder");
    let answer = m.remove_set_aside(Some(ORIGIN));
    assert!(not_joined(&answer, &m.folder), "{answer:?}");
}

#[test]
fn joined_saved_remove_deletes_folder_branch_and_snapshot_in_one_exact_op_and_recreated_branch_repeats() {
    let m = Removal::new();
    m.snapshot();
    let record = record_bytes(&m);
    let mut expected_refs = refs(m.f.git);
    expected_refs.remove(BRANCH);
    expected_refs.remove(SNAP);
    let start = records(&m.f).len();
    assert!(matches!(m.remove_set_aside(Some(ORIGIN)).unwrap(), Removed::Present { kept: None }));
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    assert_eq!(refs(m.f.git), expected_refs);
    let ops = records(&m.f);
    assert_delete_pair(&ops[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    assert_eq!(ops[start].key, format!("folders:remove:{BRANCH}@{}", m.f.head));
    assert_eq!(ops[start].reason, format!("remove folder branch {BRANCH}"));
    recreate(&m, &m.f.head, &record);
    m.snapshot();
    let start = records(&m.f).len();
    assert!(matches!(m.remove_set_aside(Some(ORIGIN)).unwrap(), Removed::Present { kept: None }));
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    assert_eq!(refs(m.f.git), expected_refs);
    let ops = records(&m.f);
    assert_delete_pair(&ops[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    assert_eq!(ops[start].key, format!("folders:remove:{BRANCH}@{}:{}", m.f.head, ops[start].op_id));
}

#[test]
fn unsaved_refused_files_and_invalid_folder_states_preserve_real_work_refs_index_record_and_log() {
    for case in ["unsaved", "cap", "not-joined", "detached", "unborn", "no-record", "wrong-branch", "missing-zone", "untracked"] {
        let m = Removal::new();
        m.snapshot();
        match case {
            "not-joined" => {
                write(&m.f, &m.folder, "kit/zone/request-only", b"request work\n");
                commit(&m.f, &m.folder, "request not in zone");
            }
            "detached" => detach(&m),
            "unborn" => {
                set_ref(m.f.git, "refs/heads/unborn", None, &m.f.head);
                m.f.git.put_on_branch(&m.folder, "refs/heads/unborn", None).unwrap();
                delete_ref(&m.f, "refs/heads/unborn");
            }
            "no-record" => {
                m.f.files.remove_file(&record_path(&m.git_dir)).unwrap();
            }
            "wrong-branch" => {
                set_ref(m.f.git, "refs/heads/wrong-branch", None, &m.f.head);
                m.f.git.put_on_branch(&m.folder, "refs/heads/wrong-branch", None).unwrap();
            }
            "missing-zone" => delete_ref(&m.f, ZONE),
            "untracked" => write(&m.f, &m.folder, "local-only", b"must survive\n"),
            _ => {}
        }
        let before = observe(&m);
        let start = records(&m.f).len();
        let refused = if case == "cap" { vec![PathBuf::from("large-file")] } else { vec![] };
        let error = remove_at(&m.f, &m.folder, case != "unsaved", &refused, Some(17)).expect_err(case);
        match (case, error) {
            ("unsaved" | "cap", FolderError::NotRemovedUnsaved { path, refused: actual, cap }) => {
                assert_eq!(path, m.folder);
                assert_eq!(actual, refused);
                assert_eq!(cap, Some(17));
            }
            ("not-joined", FolderError::NotJoined { path, branch, zone_branch }) => {
                assert_eq!(path, m.folder);
                assert_eq!(branch, BRANCH);
                assert_eq!(zone_branch, ZONE);
            }
            ("detached" | "unborn" | "no-record" | "wrong-branch", FolderError::NotAFolder { path, reason }) => {
                assert_eq!(path, m.folder);
                assert!(!reason.is_empty());
            }
            ("missing-zone", FolderError::ZoneBranchMissing { branch }) => assert_eq!(branch, "zone/red"),
            ("untracked", FolderError::MoveRefused { path, paths }) => {
                assert_eq!(path, m.folder);
                assert_eq!(paths, vec![PathBuf::from("local-only")]);
                assert_eq!(m.f.files.read(&m.git_dir.join("locked")).unwrap().unwrap(), b"ccwuji folder\n");
            }
            (_, other) => panic!("{case}: wrong refusal {other:?}"),
        }
        let mut after = observe(&m);
        if case == "untracked" {
            let ops = records(&m.f);
            assert_eq!(ops.len(), start + 2);
            assert_eq!((ops[start].phase, ops[start + 1].phase), (OpPhase::Intent, OpPhase::Failed));
            assert!(matches!(&ops[start + 1].result, Some(OpResult::StepRefused { why }) if why.contains("local-only")));
            after.log = before.log.clone();
        } else {
            assert_eq!(records(&m.f).len(), start, "{case}");
        }
        assert_eq!(after, before, "{case}");
    }
}

#[test]
fn remove_gone_folder_with_differing_snapshot_refuses_before_join_check() {
    for joined in [true, false] {
        let m = Removal::new();
        if !joined {
            write(&m.f, &m.folder, "kit/zone/request-only", b"request work\n");
            let tip = commit(&m.f, &m.folder, "request not in zone");
            set_ref(m.f.git, SNAP, None, &tip);
        }
        let entry = worktree(m.f.git, BRANCH);
        m.f.files.remove_tree(&m.folder).unwrap();
        if !joined {
            assert!(not_joined(&m.remove_set_aside(Some(ORIGIN)), &m.folder));
        }
        differing_snapshot(&m);
        let before_refs = refs(m.f.git);
        let before_log = records(&m.f);
        let before_record = record_bytes(&m);
        let error = m.remove_set_aside(Some(ORIGIN)).expect_err("differing snapshot must be kept");
        assert!(matches!(&error, FolderError::NotRemovedUnsaved { path, refused, cap }
            if path == &m.folder && refused.is_empty() && cap.is_none()), "joined={joined}: {error:?}");
        assert_eq!(refs(m.f.git), before_refs, "joined={joined}");
        assert_eq!(records(&m.f), before_log, "joined={joined}");
        assert_eq!(record_bytes(&m), before_record, "joined={joined}");
        assert_eq!(worktree(m.f.git, BRANCH).path, entry.path, "joined={joined}");
        assert!(m.f.files.entry(&m.folder).unwrap().is_none(), "joined={joined}");
    }
}

#[test]
fn remove_gone_joined_folder_tears_down_entry_and_refs_in_one_op() {
    let m = Removal::new();
    m.snapshot();
    let volume = 42;
    m.f.files.set_volume(&m.f.top, volume);
    edit_volume(&m.f, &record_path(&m.git_dir), 0, Some(volume));
    let entry = worktree(m.f.git, BRANCH);
    let start = records(&m.f).len();
    m.f.files.remove_tree(&m.folder).unwrap();
    let result = remove_at(&m.f, &m.folder, false, &[], None).unwrap();
    match result {
        Removed::Gone { evidence, kept: None } => {
            assert_eq!(evidence.record_volume, volume);
            assert_eq!(evidence.ancestor_volume, volume);
            assert_eq!(evidence.ancestor, m.f.top);
        }
        other => panic!("expected gone: {other:?}"),
    }
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert_delete_pair(&records(&m.f)[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    let expected = gone_values(&entry.path, volume);
    assert_eq!(values_from(&m.f, start), [expected.clone(), expected], "intent and done name the evidence");
}

#[test]
fn remove_refuses_unreachable_request_without_changing_its_state() {
    let m = Removal::new();
    let record_file = record_path(&m.git_dir);
    let before_record = record_bytes(&m);
    let before_refs = refs(m.f.git);
    let before_log = records(&m.f);
    m.f.files.fail_entry_at(m.folder.clone(), io::ErrorKind::PermissionDenied);
    let error = m.remove_set_aside(Some(ORIGIN)).unwrap_err();
    assert!(matches!(error, FolderError::FolderUnreachable { path, why } if path == m.folder && !why.is_empty()));
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(m.f.files.read(&record_file).unwrap().unwrap(), before_record);
    assert_eq!(m.f.files.read(&m.folder.join("kit/zone/file")).unwrap().unwrap(), b"zone\n");
    assert_eq!(records(&m.f), before_log);
}

#[test]
fn remove_refuses_gone_folder_on_another_recorded_volume_without_changes() {
    let m = Removal::new();
    m.snapshot();
    let volume = m.f.files.volume_of(&m.folder).unwrap();
    let record = record_path(&m.git_dir);
    edit_volume(&m.f, &record, volume, Some(volume.checked_add(1).unwrap()));
    let before_record = record_bytes(&m);
    let before_refs = refs(m.f.git);
    let before_log = records(&m.f);
    let entry = worktree(m.f.git, BRANCH);
    m.f.files.remove_tree(&m.folder).unwrap();
    assert!(matches!(m.remove_set_aside(Some(ORIGIN)), Err(FolderError::FolderUnreachable { path, why }) if path == m.folder && !why.is_empty()));
    assert_eq!(refs(m.f.git), before_refs);
    assert_eq!(record_bytes(&m), before_record);
    assert_eq!(records(&m.f), before_log);
    assert_eq!(worktree(m.f.git, BRANCH).path, entry.path);
}

#[test]
fn zone_folder_refuses_without_touching_its_record_files_or_log() {
    for (saved, refused, cap) in [
        (true, vec![], None),
        (false, vec![PathBuf::from("large-file")], Some(17)),
    ] {
        let m = zone_removal(Removal::new(), "standing-zone");
        let before = observe(&m);
        let worktrees = m.f.git.worktree_list().unwrap();
        let error = remove_at(&m.f, &m.folder, saved, &refused, cap).unwrap_err();
        assert!(matches!(&error, FolderError::ZoneFolder { path, zone } if path == &m.folder && zone == "red"), "saved={saved}: {error:?}");
        assert_eq!(observe(&m), before);
        assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
    }
}

#[test]
fn post_worktree_removal_git_error_is_typed_without_deleting_either_ref() {
    let m = Removal::new();
    m.snapshot();
    let before_refs = refs(m.f.git);
    m.f.git.fail_once("update_refs", GitError { args: vec![], code: Some(67), stderr: "fixture common-dir error\n".into() });
    match m.remove_set_aside(Some(ORIGIN)).expect_err("git-error") {
        FolderError::Oplog(OplogError::Git(error)) => {
            assert_eq!(error.code, Some(67));
            assert!(error.stderr.contains("fixture common-dir error"), "{error:?}");
        }
        other => panic!("git-error: wrong error {other:?}"),
    }
    assert!(m.f.files.entry(&m.folder).unwrap().is_none());
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert_eq!(refs(m.f.git), before_refs);
}

#[test]
fn remove_reports_lock_writeback_failure_after_git_refuses() {
    let m = Removal::new();
    m.snapshot();
    let entry = worktree(m.f.git, BRANCH);
    let admin = entry.admin_dir.clone().unwrap();
    let locked = admin.join("locked");
    m.f.files.create_dir_all(&admin.join("modules")).unwrap();
    m.f.files.write_whole(&admin.join("gitdir"), b"worktree/.git\n").unwrap();
    let before_refs = refs(m.f.git);
    let start = records(&m.f).len();
    m.f.git.fail_once("worktree_remove", GitError { args: vec![], code: Some(128), stderr: "fixture worktree removal refused\n".into() });
    m.f.files.fail_once(Method::WriteWhole, io::Error::from(io::ErrorKind::PermissionDenied));
    let error = m.remove_set_aside(Some(ORIGIN)).unwrap_err();
    assert!(matches!(&error, FolderError::Io { path, .. } if *path == locked), "{error:?}");
    assert!(m.f.files.read(&locked).unwrap().is_none());
    assert!(m.f.git.worktree_list().unwrap().iter().any(|w| w.path == entry.path));
    assert_eq!(refs(m.f.git), before_refs);
    let ops = records(&m.f);
    assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].phase, OpPhase::Intent);
    assert_eq!(ops[start + 1].phase, OpPhase::Failed);
    assert_eq!(ops[start].op_id, ops[start + 1].op_id);
    assert!(matches!(&ops[start + 1].result, Some(OpResult::StepRefused { why }) if why.contains("locked")));
}

#[test]
fn remove_in_place_without_gitdir_reports_partly_removed() {
    let m = Removal::new();
    m.snapshot();
    let entry = worktree(m.f.git, BRANCH);
    let admin = entry.admin_dir.clone().unwrap();
    m.f.files.create_dir_all(&admin.join("modules")).unwrap();
    let before_refs = refs(m.f.git);
    let start = records(&m.f).len();
    m.f.git.fail_once("worktree_remove", GitError::refusal(vec![], "worktree removal refused"));
    let error = m.remove_set_aside(Some(ORIGIN)).unwrap_err();
    let FolderError::PartlyRemoved { path, left } = error else { panic!("expected PartlyRemoved: {error:?}") };
    assert_eq!(path, m.folder);
    assert_eq!(left, ["Cargo.toml", "README", "kit"].map(PathBuf::from));
    assert!(m.f.files.read(&admin.join("locked")).unwrap().is_none());
    assert!(m.f.git.worktree_list().unwrap().iter().any(|w| w.path == entry.path));
    assert_eq!(refs(m.f.git), before_refs);
    let ops = records(&m.f);
    assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].phase, OpPhase::Intent);
    assert_eq!(ops[start + 1].phase, OpPhase::Failed);
    assert_eq!(ops[start].op_id, ops[start + 1].op_id);
    assert!(matches!(&ops[start + 1].result, Some(OpResult::StepRefused { why }) if why.contains("was partly removed")));
}

#[test]
fn remove_keeps_gits_refusal_without_writing_the_lock_when_gitdir_cannot_be_read() {
    let m = Removal::new();
    m.snapshot();
    let entry = worktree(m.f.git, BRANCH);
    let admin = entry.admin_dir.clone().unwrap();
    m.f.files.create_dir_all(&admin.join("modules")).unwrap();
    m.f.files.write_whole(&admin.join("gitdir"), b"worktree/.git\n").unwrap();
    m.f.files.fail_entry_at(admin.join("gitdir"), io::ErrorKind::PermissionDenied);
    let before_refs = refs(m.f.git);
    let refusal = GitError::refusal(vec![], "worktree removal refused");
    m.f.git.fail_once("worktree_remove", refusal.clone());
    let error = m.remove_set_aside(Some(ORIGIN)).unwrap_err();
    assert!(matches!(&error, FolderError::Git(e) if *e == refusal), "{error:?}");
    assert!(m.f.files.read(&admin.join("locked")).unwrap().is_none());
    assert_eq!(refs(m.f.git), before_refs);
}

#[test]
fn sweep_build_stops_with_io_naming_a_build_dir_it_cannot_inspect_or_remove() {
    for case in ["inspect", "remove"] {
        let m = Removal::new();
        let build = m.folder.join("target");
        write(&m.f, &build, "out", b"1234567");
        if case == "inspect" {
            m.f.files.fail_once_after(Method::Entry, 3, io::ErrorKind::PermissionDenied.into());
        } else {
            m.f.files.fail_once(Method::RemoveTree, io::ErrorKind::PermissionDenied.into());
        }
        let error = folders::sweep_build(m.f.git, &*m.f.files, 1_500_000_000, 0).unwrap_err();
        assert!(matches!(&error, FolderError::Io { path, source }
            if *path == build && source.kind() == io::ErrorKind::PermissionDenied), "{case}: {error:?}");
        assert_eq!(m.f.files.read(&build.join("out")).unwrap().unwrap(), b"1234567", "{case}");
    }
}

#[test]
fn sweep_build_lists_a_folder_whose_build_dir_cannot_be_measured_as_unreadable() {
    let m = Removal::new();
    let build = m.folder.join("target");
    write(&m.f, &build, "out", b"1234567");
    m.f.files.fail_entry_at(build.clone(), io::ErrorKind::PermissionDenied);
    let result = folders::sweep_build(m.f.git, &*m.f.files, 1_500_000_000, 0);
    assert!(result.is_ok(), "expected unreadable outcome, got {result:?}");
    let outcome = result.unwrap();
    let shown = m.f.files.realpath_forgiving(&m.folder).join("target");
    assert!(outcome.unreadable.iter().any(|(folder, why)| folder == &m.folder
        && why.contains(&shown.display().to_string())), "{outcome:?}");
    assert!(outcome.removed.is_empty(), "{outcome:?}");
    assert_eq!(m.f.files.read(&build.join("out")).unwrap().unwrap(), b"1234567");
}
