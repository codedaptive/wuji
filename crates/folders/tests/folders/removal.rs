// codechi:test zit
//! folders::remove_set_aside -> real gitio worktree removal -> oplog transactional ref deletion/repeat. A remove that needs
//! instrument's git shim runs in a test child (the `remove_*_shimmed_child` tests); the parent checks the state after.
//! A gone joined or unjoined folder with a differing snapshot is refused without changing its state.
use super::maintenance_support::*;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
use crate::support::assert_child_passed;
use crate::support::{run, setup, write};
use folders::{make_zone_folder_waiting, FolderError};
use crate::FOLDERS_WAIT;
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
use gitio::Oid;
use std::{fs, path::{Path, PathBuf}};

/// The receipts matcher that matches nothing: no path is a receipt, so only ancestry or a merge that changes nothing
/// takes a branch as joined.
const NO_RECEIPTS: fn(&Path) -> bool = |_| false;

/// In a child: a saved remove_set_aside of WUJI_TEST_FOLDER, with NO_RECEIPTS, under the caller's lock.
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
fn remove_in_child() -> Result<folders::Removed, FolderError> {
    let (git, common) = worker_git();
    let folder = PathBuf::from(given("WUJI_TEST_FOLDER"));
    removed_finished(caller(&git, &common, || folders::remove_set_aside(&git, &folder, true, &[], None, &NO_RECEIPTS, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)))
}
/// In a child: the ref instrument moves and the commit it moves it to.
// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
fn raced() -> (String, Oid) { (given("WUJI_TEST_REF"), Oid::parse(&given("WUJI_TEST_NEW")).unwrap()) }

fn assert_content_removed(m: &Removal, tip: &gitio::Oid, on: folders::ContentOn) {
    let result = m.remove_set_aside().unwrap();
    assert!(!m.folder.exists());
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    let kept: Vec<_> = refs(&m.f.git).into_iter()
        .filter(|(name, _)| name.starts_with("refs/wuji/dropped/red/one/"))
        .collect();
    assert_eq!(kept.len(), 1);
    assert!(kept[0].0.ends_with("/branch"));
    assert_eq!(kept[0].1, tip.as_str());
    assert_eq!(result, folders::Removed::Present {
        kept: Some(folders::Kept { ref_name: kept[0].0.clone(), on }),
    });
}

#[test]
fn remove_content_patch_id_joined_keeps_tip_after_zone_rewrites_lines() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request first\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request first"]);
    let first = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    write(&m.folder, "kit/zone/file", b"request first\nrequest second\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request second"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    run(&m.f.git, &["checkout", "zone/red"]);
    write(&m.f.repo.path, "kit/zone/unrelated", b"zone work\n");
    run(&m.f.git, &["add", "kit/zone/unrelated"]);
    run(&m.f.git, &["commit", "-m", "zone work"]);
    run(&m.f.git, &["cherry-pick", first.as_str(), tip.as_str()]);
    write(&m.f.repo.path, "kit/zone/file", b"zone rewrote first\nrequest second\n");
    run(&m.f.git, &["add", "kit/zone/file"]);
    run(&m.f.git, &["commit", "-m", "rewrite request line"]);
    m.snapshot();
    assert_content_removed(&m, &tip, folders::ContentOn::Zone);
}

#[test]
fn remove_content_tree_joined_squashed_request_keeps_tip() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request first\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request first"]);
    write(&m.folder, "kit/zone/file", b"request first\nrequest second\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request second"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    run(&m.f.git, &["checkout", "zone/red"]);
    write(&m.f.repo.path, "kit/zone/file", b"request first\nrequest second\n");
    run(&m.f.git, &["add", "kit/zone/file"]);
    run(&m.f.git, &["commit", "-m", "squashed request"]);
    m.snapshot();
    assert_content_removed(&m, &tip, folders::ContentOn::Zone);
}

#[test]
fn noncontained_joined_on_both_prefers_zone() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request work\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request work"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    run(&m.f.git, &["checkout", "zone/red"]);
    write(&m.f.repo.path, "kit/zone/file", b"request work\n");
    run(&m.f.git, &["add", "kit/zone/file"]);
    run(&m.f.git, &["commit", "-m", "squashed request"]);
    let squashed = m.f.git.read_ref("refs/heads/zone/red").unwrap().unwrap();
    run(&m.f.git, &["update-ref", ORIGIN, squashed.as_str()]);
    m.snapshot();
    assert_content_removed(&m, &tip, folders::ContentOn::Zone);
}

#[test]
fn remove_content_joined_on_origin_only_keeps_tip() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request first\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request first"]);
    write(&m.folder, "kit/zone/file", b"request first\nrequest second\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request second"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    m.snapshot();
    let before = observe(&m);
    assert!(matches!(m.remove_set_aside(), Err(FolderError::NotJoined { path, branch, zone_branch })
        if path == m.folder && branch == BRANCH && zone_branch == "refs/heads/zone/red"));
    assert_eq!(observe(&m), before);
    let tree = String::from_utf8(run(&m.local, &["rev-parse", "HEAD^{tree}"])).unwrap();
    let origin = String::from_utf8(run(&m.f.git, &["commit-tree", tree.trim(), "-p", m.f.head.as_str(), "-m", "squashed request"])).unwrap();
    run(&m.f.git, &["update-ref", ORIGIN, origin.trim()]);
    assert_content_removed(&m, &tip, folders::ContentOn::Origin);
}

#[cfg(unix)]
#[test]
fn noncontained_repeat_answers_the_recorded_kept_origin() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request first\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request first"]);
    write(&m.folder, "kit/zone/file", b"request first\nrequest second\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request second"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    let tree = String::from_utf8(run(&m.local, &["rev-parse", "HEAD^{tree}"])).unwrap();
    let squashed = String::from_utf8(run(&m.f.git, &["commit-tree", tree.trim(), "-p", m.f.head.as_str(), "-m", "squashed request"])).unwrap();
    run(&m.f.git, &["update-ref", ORIGIN, squashed.trim()]);
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    let first = m.remove_set_aside().unwrap();
    let folders::Removed::Present { kept: Some(kept) } = first else { panic!("expected a kept branch") };
    assert_eq!(kept.on, folders::ContentOn::Origin);
    assert!(kept.ref_name.starts_with("refs/wuji/dropped/red/one/"));
    assert!(kept.ref_name.ends_with("/branch"));
    assert_eq!(m.f.git.read_ref(&kept.ref_name).unwrap(), Some(tip.clone()));
    run(&m.f.git, &["update-ref", "refs/heads/zone/red", m.f.head.as_str()]);
    run(&m.f.git, &["update-ref", ORIGIN, m.f.head.as_str()]);
    assert_eq!(run(&m.f.git, &["show", "refs/heads/zone/red:kit/zone/file"]), b"zone\n");
    assert_eq!(run(&m.f.git, &["show", &format!("{ORIGIN}:kit/zone/file")]), b"zone\n");
    run(&m.f.git, &["update-ref", BRANCH, tip.as_str()]);
    run(&m.f.git, &["worktree", "add", m.folder.to_str().unwrap(), "req/red/one"]);
    fs::write(m.f.git.git_dir(&m.folder).unwrap().join("wuji-folder.json"), record).unwrap();
    let before = records(&m.f).len();
    let (mut child, marker, _) = instrument(&m.f, "delete-on-snapshot-read", BRANCH, &tip, "removal::repeat_content_removed_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).env("WUJI_TEST_SNAP", SNAP).env("WUJI_TEST_EXPECT_KEPT", &kept.ref_name).output().unwrap());
    assert_eq!(fs::read_to_string(marker).unwrap(), "deleted\n");
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(records(&m.f).len(), before);
}

#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of noncontained_repeat_answers_the_recorded_kept_origin"]
fn repeat_content_removed_shimmed_child() {
    assert_eq!(remove_in_child().unwrap(), folders::Removed::Present {
        kept: Some(folders::Kept { ref_name: given("WUJI_TEST_EXPECT_KEPT"), on: folders::ContentOn::Origin }),
    });
}

#[test]
fn completed_remove_again_is_not_a_folder_and_changes_nothing() {
    let m = Removal::new();
    m.snapshot();
    assert_eq!(m.remove_set_aside().unwrap(), folders::Removed::Present { kept: None });
    assert!(!m.folder.exists());
    let before_refs = refs(&m.f.git);
    let before_log = log(&m.f);
    let count = records(&m.f).len();
    let worktrees = m.f.git.worktree_list().unwrap();
    assert!(worktrees.iter().all(|w| w.path != m.folder));
    assert!(matches!(m.remove_set_aside(), Err(FolderError::NotAFolder { path, .. }) if path == m.folder));
    assert!(!m.folder.exists());
    assert_eq!(refs(&m.f.git), before_refs);
    assert_eq!(log(&m.f), before_log);
    assert_eq!(records(&m.f).len(), count);
    assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
}

#[test]
fn contained_again_after_zone_rewrite_refuses_without_changes() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request work\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request work"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    run(&m.f.git, &["update-ref", "refs/heads/zone/red", tip.as_str()]);
    assert_eq!(m.remove_set_aside().unwrap(), folders::Removed::Present { kept: None });
    run(&m.f.git, &["update-ref", BRANCH, tip.as_str()]);
    run(&m.f.git, &["worktree", "add", m.folder.to_str().unwrap(), "req/red/one"]);
    fs::write(m.f.git.git_dir(&m.folder).unwrap().join("wuji-folder.json"), record).unwrap();
    run(&m.f.git, &["update-ref", "refs/heads/zone/red", m.f.head.as_str()]);
    run(&m.f.git, &["update-ref", ORIGIN, m.f.head.as_str()]);
    let before = observe(&m);
    let worktrees = m.f.git.worktree_list().unwrap();
    assert!(matches!(m.remove_set_aside(), Err(FolderError::NotJoined { path, branch, zone_branch })
        if path == m.folder && branch == BRANCH && zone_branch == "refs/heads/zone/red"));
    assert_eq!(observe(&m), before);
    assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
}

#[test]
fn noncontained_again_keeps_a_new_ref_on_origin() {
    let m = Removal::new();
    write(&m.folder, "kit/zone/file", b"request work\n");
    run(&m.local, &["add", "kit/zone/file"]);
    run(&m.local, &["commit", "-m", "request work"]);
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    let tree = String::from_utf8(run(&m.local, &["rev-parse", "HEAD^{tree}"])).unwrap();
    let origin = String::from_utf8(run(&m.f.git, &["commit-tree", tree.trim(), "-p", m.f.head.as_str(), "-m", "squashed request"])).unwrap();
    run(&m.f.git, &["update-ref", ORIGIN, origin.trim()]);
    let folders::Removed::Present { kept: Some(first) } = m.remove_set_aside().unwrap() else { panic!("expected first kept ref") };
    assert_eq!(first.on, folders::ContentOn::Origin);
    run(&m.f.git, &["update-ref", BRANCH, tip.as_str()]);
    run(&m.f.git, &["worktree", "add", m.folder.to_str().unwrap(), "req/red/one"]);
    fs::write(m.f.git.git_dir(&m.folder).unwrap().join("wuji-folder.json"), record).unwrap();
    let folders::Removed::Present { kept: Some(second) } = m.remove_set_aside().unwrap() else { panic!("expected second kept ref") };
    assert_eq!(second.on, folders::ContentOn::Origin);
    assert_ne!(first.ref_name, second.ref_name);
    assert!(second.ref_name.starts_with("refs/wuji/dropped/red/one/"));
    assert!(second.ref_name.ends_with("/branch"));
    assert_eq!(m.f.git.read_ref(&first.ref_name).unwrap(), Some(tip.clone()));
    assert_eq!(m.f.git.read_ref(&second.ref_name).unwrap(), Some(tip));
}

#[test]
fn off_branch_with_a_done_remove_is_refused_without_changes() {
    let m = Removal::new();
    let other = m.f.repo.path.join("other-request");
    folders::make_request_folder_waiting(&setup(&m.f.git, &other), "red", "two", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
    let branch = "refs/heads/req/red/two";
    let tip = m.f.git.read_ref(branch).unwrap().unwrap();
    let first = removed_finished(caller(&m.f.git, &m.f.common, || folders::remove_set_aside(
        &m.f.git, &other, true, &[], None, &NO_RECEIPTS, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT))).unwrap();
    assert_eq!(first, folders::Removed::Present { kept: None });
    assert!(records(&m.f).iter().any(|r| r.key == format!("folders:remove:{branch}@{tip}") && r.phase == oplog::OpPhase::Done));
    run(&m.f.git, &["update-ref", branch, tip.as_str()]);
    run(&m.local, &["checkout", "req/red/two"]);
    let before = observe(&m);
    let worktrees = m.f.git.worktree_list().unwrap();
    assert!(matches!(m.remove_set_aside(), Err(FolderError::NotAFolder { path, .. }) if path == m.folder));
    assert_eq!(observe(&m), before);
    assert_eq!(m.f.git.worktree_list().unwrap(), worktrees);
}

#[test]
fn zone_folder_with_a_done_remove_is_refused_without_changes() {
    let m = Removal::new();
    let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
    assert_eq!(m.remove_set_aside().unwrap(), folders::Removed::Present { kept: None });
    assert!(records(&m.f).iter().any(|r| r.key == format!("folders:remove:{BRANCH}@{tip}") && r.phase == oplog::OpPhase::Done));
    let zone = m.f.repo.path.join("standing-zone-repeat");
    make_zone_folder_waiting(&setup(&m.f.git, &zone), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
    run(&m.f.git, &["update-ref", BRANCH, tip.as_str()]);
    let local = gitio::Git::new(zone.clone());
    run(&local, &["checkout", "req/red/one"]);
    let git_dir = m.f.git.git_dir(&zone).unwrap();
    let zone_m = Removal { f: m.f, folder: zone, local, git_dir };
    let before = observe(&zone_m);
    let worktrees = zone_m.f.git.worktree_list().unwrap();
    assert!(matches!(zone_m.remove_set_aside(), Err(FolderError::ZoneFolder { path, zone })
        if path == zone_m.folder && zone == "red"));
    assert_eq!(observe(&zone_m), before);
    assert_eq!(zone_m.f.git.worktree_list().unwrap(), worktrees);
}

#[cfg(unix)]
#[test]
fn corrupt_done_remove_refuses_zone_again_and_off_branch_after_ref_disappears() {
    for zone_folder in [true, false] {
        let mut m = Removal::new();
        let branch = if zone_folder {
            run(&m.f.git, &["worktree", "unlock", m.folder.to_str().unwrap()]);
            m.f.git.worktree_remove(&m.folder, true).unwrap();
            let zone = m.f.repo.path.join("standing-zone-corrupt");
            make_zone_folder_waiting(&setup(&m.f.git, &zone), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
            let local = gitio::Git::new(zone.clone());
            run(&local, &["checkout", "req/red/one"]);
            let git_dir = m.f.git.git_dir(&zone).unwrap();
            m = Removal { f: m.f, folder: zone, local, git_dir };
            BRANCH
        } else {
            let other = m.f.repo.path.join("other-request-corrupt");
            folders::make_request_folder_waiting(&setup(&m.f.git, &other), "red", "two", &["kit/zone".into()], FOLDERS_WAIT).unwrap();
            run(&m.f.git, &["worktree", "unlock", other.to_str().unwrap()]);
            m.f.git.worktree_remove(&other, true).unwrap();
            run(&m.local, &["checkout", "req/red/two"]);
            "refs/heads/req/red/two"
        };
        let tip = m.f.git.read_ref(branch).unwrap().unwrap();
        let op = oplog::Op {
            op_id: "corrupt-remove".into(),
            key: format!("folders:remove:{branch}@{tip}"),
            kind: "folders:remove".into(),
            actor: ACTOR.into(),
            reason: "remove folder".into(),
            at: 1,
            moves: vec![oplog::RefMove {
                refname: "refs/wuji/dropped/red/one/corrupt/branch".into(),
                old: None,
                new: tip.clone(),
            }],
        };
        let values = vec![("kept.on".into(), "sideways".into())];
        let applied = oplog::apply_with_values(&m.f.git, &m.f.common, &op, &values).unwrap();
        assert!(matches!(applied.outcome, oplog::ApplyOutcome::Done(_)));
        assert_eq!(applied.values, values);
        let before = observe(&m);
        let worktrees = m.f.git.worktree_list().unwrap();
        let (mut child, marker, _) = instrument(&m.f, "delete-on-snapshot-read", branch, &tip, "removal::corrupt_done_refusal_shimmed_child");
        assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).env("WUJI_TEST_SNAP", SNAP)
            .env("WUJI_TEST_ZONE_FOLDER", if zone_folder { "yes" } else { "no" }).output().unwrap());
        if zone_folder {
            assert!(!marker.exists());
            assert_eq!(m.f.git.read_ref(branch).unwrap(), Some(tip));
        } else {
            assert_eq!(fs::read_to_string(marker).unwrap(), "deleted\n");
            assert_eq!(m.f.git.read_ref(branch).unwrap(), None);
            run(&m.f.git, &["update-ref", branch, tip.as_str()]);
        }
        assert_eq!(observe(&m), before, "zone_folder={zone_folder}");
        assert_eq!(m.f.git.worktree_list().unwrap(), worktrees, "zone_folder={zone_folder}");
    }
}

#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of corrupt_done_remove_refuses_zone_again_and_off_branch_after_ref_disappears"]
fn corrupt_done_refusal_shimmed_child() {
    let folder = PathBuf::from(given("WUJI_TEST_FOLDER"));
    let error = remove_in_child().unwrap_err();
    if given("WUJI_TEST_ZONE_FOLDER") == "yes" {
        assert!(matches!(&error, FolderError::ZoneFolder { path, zone } if path == &folder && zone == "red"), "{error:?}");
    } else {
        assert!(matches!(&error, FolderError::NotAFolder { path, .. } if path == &folder), "{error:?}");
    }
}

#[test]
fn remove_request_gitlink_change_refuses_as_not_joined() {
    let m = Removal::new();
    m.snapshot();
    run(&m.local, &["update-index", "--add", "--cacheinfo", "160000", m.f.head.as_str(), "kit/zone/gitlink"]);
    run(&m.local, &["commit", "-m", "request gitlink"]);
    let error = m.remove_set_aside().expect_err("gitlink change must not be joined");
    assert!(matches!(&error, FolderError::NotJoined { path, branch, zone_branch }
        if path == &m.folder && branch == BRANCH && zone_branch == "refs/heads/zone/red"), "{error:?}");
}

#[cfg(unix)]
#[test]
fn remove_content_through_symlinked_parent() {
    let m = Removal::new();
    let link = m.f.repo.path.join("parent-link");
    std::os::unix::fs::symlink(&m.f.repo.path, &link).unwrap();
    let linked_folder = link.join("removable");
    m.snapshot();
    let result = removed_finished(caller(&m.f.git, &m.f.common, || folders::remove_set_aside(
        &m.f.git, &linked_folder, true, &[], None, &NO_RECEIPTS, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)));
    assert!(matches!(result, Ok(folders::Removed::Present { kept: None })), "{result:?}");
    assert!(!m.folder.exists());
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
}

#[test]
fn joined_saved_remove_deletes_folder_branch_and_snapshot_in_one_exact_op_and_recreated_branch_repeats() {
    let m = Removal::new(); m.snapshot();
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    let mut expected_refs = refs(&m.f.git); expected_refs.remove(BRANCH); expected_refs.remove(SNAP);
    let start = records(&m.f).len();
    assert!(matches!(m.remove_set_aside().unwrap(), folders::Removed::Present { kept: None }));
    assert!(!m.folder.exists());
    assert_eq!(refs(&m.f.git), expected_refs);
    let ops = records(&m.f);
    assert_delete_pair(&ops[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    assert_eq!(ops[start].key, format!("folders:remove:{BRANCH}@{}", m.f.head));
    assert_eq!(ops[start].reason, format!("remove folder branch {BRANCH}"));
    recreate(&m, &record); m.snapshot();
    let start = records(&m.f).len();
    assert!(matches!(m.remove_set_aside().unwrap(), folders::Removed::Present { kept: None }));
    assert!(!m.folder.exists());
    assert_eq!(refs(&m.f.git), expected_refs);
    let ops = records(&m.f);
    assert_delete_pair(&ops[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    assert_eq!(ops[start].key, format!("folders:remove:{BRANCH}@{}:{}", m.f.head, ops[start].op_id));
}

#[test]
fn unsaved_refused_files_and_invalid_folder_states_preserve_real_work_refs_index_record_and_log() {
    for case in ["unsaved", "cap", "not-joined", "detached", "unborn", "no-record", "wrong-branch", "missing-zone", "untracked"] {
        let m = Removal::new(); m.snapshot();
        match case {
            // A commit that changes a file the zone lacks: remove_set_aside's merge-joined rule takes a commit whose
            // tree equals the zone tip's as joined (SPEC-folders WO-folders-5 "Joined").
            "not-joined" => { write(&m.folder, "kit/zone/request-only", b"request work\n"); run(&m.local, &["add", "kit/zone"]); run(&m.local, &["commit", "-q", "-m", "request not in zone"]); }
            "detached" => { run(&m.local, &["checkout", "--detach", "HEAD"]); }
            "unborn" => { run(&m.local, &["symbolic-ref", "HEAD", "refs/heads/unborn"]); }
            "no-record" => { fs::remove_file(m.git_dir.join("wuji-folder.json")).unwrap(); }
            "wrong-branch" => { run(&m.local, &["checkout", "-b", "wrong-branch"]); }
            "missing-zone" => { run(&m.f.git, &["update-ref", "-d", "refs/heads/zone/red"]); }
            "untracked" => { write(&m.folder, "local-only", b"must survive\n"); }
            _ => {}
        }
        let before = observe(&m); let start = records(&m.f).len();
        let refused = if case == "cap" { vec![PathBuf::from("large-file")] } else { vec![] };
        let error = removed_finished(caller(&m.f.git, &m.f.common, || folders::remove_set_aside(&m.f.git, &m.folder, case != "unsaved", &refused, Some(17), &NO_RECEIPTS, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT))).expect_err(case);
        match (case, error) {
            ("unsaved" | "cap", FolderError::NotRemovedUnsaved { path, refused: actual, cap }) => {
                assert_eq!(path, m.folder); assert_eq!(actual, refused); assert_eq!(cap, Some(17));
            }
            ("not-joined", FolderError::NotJoined { path, branch, zone_branch }) => {
                assert_eq!(path, m.folder); assert_eq!(branch, BRANCH); assert_eq!(zone_branch, "refs/heads/zone/red");
            }
            ("detached" | "unborn" | "no-record" | "wrong-branch", FolderError::NotAFolder { path, reason }) => { assert_eq!(path, m.folder); assert!(!reason.is_empty()); }
            ("missing-zone", FolderError::ZoneBranchMissing { branch }) => assert_eq!(branch, "zone/red"),
            ("untracked", FolderError::MoveRefused { path, paths }) => {
                assert_eq!(path, m.folder); assert_eq!(paths, vec![PathBuf::from("local-only")]);
                assert_eq!(fs::read(m.git_dir.join("locked")).unwrap(), b"ccwuji folder\n");
            }
            (_, other) => panic!("{case}: wrong refusal {other:?}"),
        }
        let mut after = observe(&m);
        if case == "untracked" {
            // Refused inside the op's step: its intent and a step-refused record are logged, and no ref moved.
            let ops = records(&m.f);
            assert_eq!(ops.len(), start + 2);
            assert_eq!((ops[start].phase, ops[start + 1].phase), (oplog::OpPhase::Intent, oplog::OpPhase::Failed));
            assert!(matches!(&ops[start + 1].result, Some(oplog::OpResult::StepRefused { why }) if why.contains("local-only")));
            after.log = before.log.clone();
        } else {
            assert_eq!(records(&m.f).len(), start, "{case}");
        }
        assert_eq!(after, before, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn remove_gone_folder_with_differing_snapshot_refuses_before_join_check() {
    for (joined, non_utf8) in [(true, false), (false, false), (true, true), (false, true)] {
        let m = Removal::new();
        if !joined {
            write(&m.folder, "kit/zone/request-only", b"request work\n");
            run(&m.local, &["add", "kit/zone"]);
            run(&m.local, &["commit", "-q", "-m", "request not in zone"]);
            let tip = m.f.git.read_ref(BRANCH).unwrap().unwrap();
            run(&m.f.git, &["update-ref", SNAP, tip.as_str()]);
        }
        let entry = worktree(&m.f.git, BRANCH);
        fs::remove_dir_all(&m.folder).unwrap();
        if !joined {
            assert!(matches!(m.remove_set_aside(), Err(FolderError::NotJoined { path, branch, zone_branch })
                if path == m.folder && branch == BRANCH && zone_branch == "refs/heads/zone/red"));
        }
        if non_utf8 {
            let tree = String::from_utf8(run(&m.f.git, &["rev-parse", "HEAD:kit"])).unwrap();
            let commit = non_utf8_commit(&m, &tree);
            run(&m.f.git, &["update-ref", SNAP, commit.as_str()]);
        } else {
            differing_snapshot(&m);
        }
        let before_refs = refs(&m.f.git);
        let before_log = log(&m.f);
        let record = m.git_dir.join("wuji-folder.json");
        let before_record = fs::read(&record).unwrap();
        let error = m.remove_set_aside().expect_err("differing snapshot must be kept");
        assert!(matches!(&error, FolderError::NotRemovedUnsaved { path, refused, cap }
            if path == &m.folder && refused.is_empty() && cap.is_none()), "joined={joined} non_utf8={non_utf8}: {error:?}");
        assert_eq!(refs(&m.f.git), before_refs, "joined={joined}");
        assert_eq!(log(&m.f), before_log, "joined={joined}");
        assert_eq!(fs::read(record).unwrap(), before_record, "joined={joined}");
        assert_eq!(worktree(&m.f.git, BRANCH).path, entry.path, "joined={joined}");
        assert!(!m.folder.exists(), "joined={joined}");
    }
}

#[cfg(unix)]
#[test]
fn remove_gone_joined_folder_tears_down_entry_and_refs_in_one_op() {
    use std::os::unix::fs::MetadataExt;
    let m = Removal::new(); m.snapshot();
    let volume = fs::symlink_metadata(&m.folder).unwrap().dev();
    let parent = fs::canonicalize(m.folder.parent().unwrap()).unwrap();
    let entry = worktree(&m.f.git, BRANCH);
    let admin = entry.admin_dir.unwrap();
    let start = records(&m.f).len();
    fs::remove_dir_all(&m.folder).unwrap();
    let result = removed_finished(caller(&m.f.git, &m.f.common, || folders::remove_set_aside(&m.f.git, &m.folder, false, &[], None, &NO_RECEIPTS, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT))).unwrap();
    match result {
        folders::Removed::Gone { evidence, kept: None } => {
            assert_eq!(evidence.record_volume, volume);
            assert_eq!(evidence.ancestor_volume, volume);
            assert_eq!(fs::canonicalize(evidence.ancestor).unwrap(), parent);
        }
        other => panic!("expected gone: {other:?}"),
    }
    assert!(m.f.git.worktree_list().unwrap().iter().all(|w| w.branch.as_deref() != Some(BRANCH)));
    assert!(!admin.exists());
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None);
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    assert_delete_pair(&records(&m.f)[start..], "folder-remove", &[BRANCH, SNAP], &m.f.head);
    let expected = gone_values(&entry.path, volume);
    assert_eq!(values_from(&m.f, start), [expected.clone(), expected], "intent and done name the evidence");
}

#[cfg(unix)]
#[test]
fn remove_refuses_unreachable_request_without_changing_its_state() {
    let f = crate::support::Fixture::new();
    let (parent, folder) = nested_request(&f);
    let record_file = folders::record::record_path(&f.git.git_dir(&folder).unwrap());
    let before_record = fs::read(&record_file).unwrap();
    let before_refs = refs(&f.git); let before_log = log(&f);
    let guard = DenyAccess::new(&parent);
    assert_eq!(fs::symlink_metadata(&folder).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let error = removed_finished(caller(&f.git, &f.common, || folders::remove_set_aside(&f.git, &folder, true, &[], None, &NO_RECEIPTS, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT))).unwrap_err();
    assert!(matches!(error, FolderError::FolderUnreachable { path, why } if path == folder && !why.is_empty()));
    drop(guard);
    assert_eq!(refs(&f.git), before_refs);
    assert_eq!(fs::read(&record_file).unwrap(), before_record);
    assert_eq!(fs::read(folder.join("kit/zone/file")).unwrap(), b"zone\n");
    assert_eq!(log(&f), before_log);
}

#[cfg(unix)]
#[test]
fn remove_refuses_gone_folder_on_another_recorded_volume_without_changes() {
    use std::os::unix::fs::MetadataExt;
    let m = Removal::new(); m.snapshot();
    let volume = fs::symlink_metadata(&m.folder).unwrap().dev();
    let record = m.git_dir.join("wuji-folder.json");
    edit_volume(&record, volume, Some(volume.checked_add(1).unwrap()));
    let before_record = fs::read(&record).unwrap();
    let before_refs = refs(&m.f.git); let before_log = log(&m.f);
    let entry = worktree(&m.f.git, BRANCH);
    fs::remove_dir_all(&m.folder).unwrap();
    assert!(matches!(m.remove_set_aside(), Err(FolderError::FolderUnreachable { path, why }) if path == m.folder && !why.is_empty()));
    assert_eq!(refs(&m.f.git), before_refs);
    assert_eq!(fs::read(record).unwrap(), before_record);
    assert_eq!(log(&m.f), before_log);
    assert_eq!(worktree(&m.f.git, BRANCH).path, entry.path);
}

#[test]
fn zone_folder_refuses_without_touching_its_record_files_or_log() {
    for (saved, refused, cap) in [
        (true, vec![], None),
        (false, vec![PathBuf::from("large-file")], Some(17)),
    ] {
        let m = Removal::new();
        let zone = m.f.repo.path.join("standing-zone");
        make_zone_folder_waiting(&setup(&m.f.git, &zone), "red", &["kit/zone".into()], None, FOLDERS_WAIT).unwrap();
        let local = gitio::Git::new(zone.clone());
        let git_dir = m.f.git.git_dir(&zone).unwrap();
        let zone_m = Removal { f: m.f, folder: zone, local, git_dir };
        let before = observe(&zone_m);
        let count = records(&zone_m.f).len();
        let worktrees = zone_m.f.git.worktree_list().unwrap();
        let error = caller(&zone_m.f.git, &zone_m.f.common, || folders::remove_set_aside(
            &zone_m.f.git, &zone_m.folder, saved, &refused, cap, &NO_RECEIPTS, ORIGIN, ACTOR, &oplog::KillPidProbe, crate::FOLDERS_WAIT)).unwrap_err();
        assert!(matches!(&error, FolderError::ZoneFolder { path, zone } if path == &zone_m.folder && zone == "red"), "saved={saved}: {error:?}");
        assert_eq!(observe(&zone_m), before);
        assert_eq!(records(&zone_m.f).len(), count);
        assert_eq!(zone_m.f.git.worktree_list().unwrap(), worktrees);
    }
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn snapshot_raced_after_actual_worktree_removal_keeps_both_refs_and_sweep_finishes_leftovers() {
    let m = Removal::new(); m.snapshot();
    let next = child(&m.f, "concurrent snapshot");
    let (mut child, marker, _) = instrument(&m.f, "move-ref", SNAP, &next, "removal::remove_snapshot_raced_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).output().unwrap());
    assert_eq!(fs::read(marker).unwrap(), b"removed\n"); assert!(!m.folder.exists());
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()));
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), Some(next));
    let start = records(&m.f).len();
    let deleted = sweep(&m.f, &m.f.git, &[], &[], &[]).unwrap();
    assert_eq!(deleted, [BRANCH.to_string(), SNAP.to_string()]);
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), None); assert_eq!(m.f.git.read_ref(SNAP).unwrap(), None);
    let ops = records(&m.f); assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].kind, "folder-sweep-refs"); assert_eq!(ops[start + 1].result, Some(oplog::OpResult::Moved));
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn repeated_remove_with_branch_moved_after_worktree_removal_refuses_and_keeps_the_refs() {
    let m = Removal::new(); m.snapshot();
    let record = fs::read(m.git_dir.join("wuji-folder.json")).unwrap();
    m.remove_set_aside().unwrap(); recreate(&m, &record); m.snapshot();
    let start = records(&m.f).len(); let next = child(&m.f, "branch raced on repeat");
    let (mut child, _, _) = instrument(&m.f, "move-ref", BRANCH, &next, "removal::remove_branch_raced_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).output().unwrap());
    assert!(!m.folder.exists()); assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(next));
    assert_eq!(m.f.git.read_ref(SNAP).unwrap(), Some(m.f.head.clone()));
    let ops = records(&m.f);
    assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].kind, "folder-remove");
    assert_eq!(ops[start].phase, oplog::OpPhase::Intent);
    assert_eq!(ops[start + 1].op_id, ops[start].op_id);
    assert!(matches!(&ops[start + 1].result, Some(oplog::OpResult::Stale { refname, actual: Some(_) }) if refname == BRANCH));
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
fn post_worktree_removal_git_error_is_typed_without_deleting_either_ref() {
    let m = Removal::new(); m.snapshot();
    let before_refs = refs(&m.f.git);
    let (mut child, marker, _) = instrument(&m.f, "git-error", SNAP, &m.f.head, "removal::remove_post_removal_error_shimmed_child");
    assert_child_passed(&child.env("WUJI_TEST_FOLDER", &m.folder).output().unwrap());
    assert_eq!(fs::read(marker).unwrap(), b"removed\n"); assert!(!m.folder.exists());
    assert_eq!(refs(&m.f.git), before_refs);
}

#[cfg(unix)]
#[test]
fn remove_reports_lock_writeback_failure_after_git_refuses() {
    use std::os::unix::fs::PermissionsExt;
    let m = Removal::new(); m.snapshot();
    let entry = worktree(&m.f.git, BRANCH);
    let admin = entry.admin_dir.as_ref().unwrap();
    let before_refs = refs(&m.f.git);
    let start = records(&m.f).len();
    let (mut child, _, _) = instrument(&m.f, "refuse-readonly", "", &m.f.head, "removal::remove_lock_writeback_failure_shimmed_child");
    let output = child.env("WUJI_TEST_FOLDER", &m.folder).env("WUJI_TEST_ADMIN", admin).output();
    fs::set_permissions(admin, fs::Permissions::from_mode(0o755)).unwrap();
    assert_child_passed(&output.unwrap());
    assert!(!admin.join("locked").exists());
    assert!(m.f.git.worktree_list().unwrap().iter().any(|w| w.path == entry.path));
    assert_eq!(refs(&m.f.git), before_refs);
    let ops = records(&m.f);
    assert_eq!(ops.len(), start + 2);
    assert_eq!(ops[start].phase, oplog::OpPhase::Intent);
    assert_eq!(ops[start + 1].phase, oplog::OpPhase::Failed);
    assert_eq!(ops[start].op_id, ops[start + 1].op_id);
    assert!(matches!(&ops[start + 1].result, Some(oplog::OpResult::StepRefused { why }) if why.contains("locked")));
}

#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of remove_reports_lock_writeback_failure_after_git_refuses"]
fn remove_lock_writeback_failure_shimmed_child() {
    let locked = PathBuf::from(given("WUJI_TEST_ADMIN")).join("locked");
    let error = remove_in_child().unwrap_err();
    assert!(matches!(&error, FolderError::Io { path, .. } if *path == locked), "{error:?}");
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of snapshot_raced_after_actual_worktree_removal_keeps_both_refs_and_sweep_finishes_leftovers"]
fn remove_snapshot_raced_shimmed_child() {
    let (snap, next) = raced();
    let folder = PathBuf::from(given("WUJI_TEST_FOLDER"));
    let error = remove_in_child().unwrap_err();
    assert!(matches!(&error, FolderError::RemovedRefsLeft { path, branch, moved, at } if path == &folder && branch == BRANCH && moved == &snap && at == &Some(next.clone())), "{error:?}");
    assert!(error.to_string().contains("next step: none needed now; the harness's ref sweep deletes both"));
    assert!(!error.to_string().contains("ccwuji sweep"));
    // The old command names are split so the leftover-name search stays clean.
    for old in [concat!("mor", "tar sweep"), concat!("m", "r sweep")] {
        assert!(!error.to_string().contains(old), "{error}");
    }
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of repeated_remove_with_branch_moved_after_worktree_removal_refuses_and_keeps_the_refs"]
fn remove_branch_raced_shimmed_child() {
    let (branch_ref, next) = raced();
    assert!(matches!(remove_in_child().unwrap_err(), FolderError::RemovedRefsLeft { branch, moved, at, .. } if branch == BRANCH && moved == branch_ref && at == Some(next)));
}

// Unix only: a git shim script (testkit's #!/bin/sh `git` with an exec bit, first on PATH).
#[cfg(unix)]
#[test]
#[ignore = "runs only as the shimmed child of post_worktree_removal_git_error_is_typed_without_deleting_either_ref"]
fn remove_post_removal_error_shimmed_child() {
    match remove_in_child().expect_err("git-error") {
        FolderError::Oplog(oplog::OplogError::Git(error)) => {
            assert_eq!(error.code, Some(67));
            assert!(error.stderr.contains("fixture common-dir error"), "{error:?}");
        }
        other => panic!("git-error: wrong error {other:?}"),
    }
}

fn recreate(m: &Removal, record: &[u8]) {
    run(&m.f.git, &["update-ref", BRANCH, m.f.head.as_str()]);
    run(&m.f.git, &["worktree", "add", m.folder.to_str().unwrap(), "req/red/one"]);
    fs::write(m.f.git.git_dir(&m.folder).unwrap().join("wuji-folder.json"), record).unwrap();
}
