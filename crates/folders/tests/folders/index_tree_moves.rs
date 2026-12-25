// codechi:test zit
use super::index_tree_support::{TreeFixture, ADDED, KEEP, RESOLVED, ZONE};
use super::maintenance_support::refs;
use super::move_support::{assert_move_op, assert_step_refused, caller_move, ACTOR};
use crate::support::{folder_log, write};
use crate::FOLDERS_WAIT;
use folders::record::record_path;
use folders::move_folder_with_receipts;
use wuji_types::{FolderError, HeldLockError};
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRepo};

const LOCAL_EDIT: &[u8] = b"local edit outside the zone and the resolve\n";
const LOCAL_ONLY: &str = "kit/zone/local-only";
const LOCAL_ONLY_BYTES: &[u8] = b"untracked work in neither tree\n";

fn assert_files_at_new(m: &TreeFixture, untracked: &[&str]) {
    assert_eq!(m.read(ZONE), b"zone change at new\n");
    assert_eq!(m.read(RESOLVED), b"resolution bytes\n");
    assert_eq!(m.read(ADDED), b"added at new\n");
    assert_eq!(m.read(KEEP), LOCAL_EDIT);
    let status = m.status();
    assert_eq!(status.changed, [PathBuf::from(KEEP)]);
    assert_eq!(
        status.untracked,
        untracked.iter().map(PathBuf::from).collect::<Vec<_>>(),
        "{status:?}"
    );
}

#[test]
fn after_a_resolve_index_and_files_reach_new_with_other_edits_kept_and_no_op_logged() {
    let m = TreeFixture::new();
    write(&m.f, &m.folder, KEEP, LOCAL_EDIT);
    write(&m.f, &m.folder, LOCAL_ONLY, LOCAL_ONLY_BYTES);
    m.branch_at_new();
    let log = m.log();
    m.move_with_tree().unwrap();
    assert_files_at_new(&m, &[LOCAL_ONLY]);
    assert_eq!(m.read(LOCAL_ONLY), LOCAL_ONLY_BYTES);
    assert_eq!(m.log(), log, "the branch was already at N: no op");
    assert_eq!(m.branch(), Some(m.new.clone()));
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
}

#[test]
fn a_repeat_after_a_completed_move_finishes_with_no_refusal_and_changes_nothing() {
    let m = TreeFixture::new();
    write(&m.f, &m.folder, KEEP, LOCAL_EDIT);
    m.branch_at_new();
    let log = m.log();
    m.move_with_tree().unwrap();
    let first = (
        m.index_tree(),
        m.read(ZONE),
        m.read(RESOLVED),
        m.read(ADDED),
        m.read(KEEP),
        m.log(),
    );
    m.move_with_tree().unwrap();
    assert_eq!(
        (
            m.index_tree(),
            m.read(ZONE),
            m.read(RESOLVED),
            m.read(ADDED),
            m.read(KEEP),
            m.log()
        ),
        first
    );
    assert_files_at_new(&m, &[]);
    assert_eq!(m.log(), log);
    assert_eq!(m.branch(), Some(m.new.clone()));
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
}

#[test]
fn killed_between_set_index_and_the_move_finishes_once_on_repeat() {
    let m = TreeFixture::new();
    write(&m.f, &m.folder, KEEP, LOCAL_EDIT);
    m.branch_at_new();
    m.f.git.set_index(&m.folder, &m.tree).unwrap();
    assert_eq!(m.index_tree(), m.tree);
    let log = m.log();
    m.move_with_tree().unwrap();
    assert_eq!(m.index_tree(), m.tree_of(&m.new));
    assert_eq!(m.read(RESOLVED), b"resolution bytes\n");
    assert_eq!(m.read(ADDED), b"added at new\n");
    assert_eq!(m.read(KEEP), LOCAL_EDIT);
    assert_eq!(m.read(ZONE), b"zone change at new\n");
    assert_eq!(m.status().changed, [PathBuf::from(KEEP)]);
    assert_eq!(m.log(), log);
}

#[test]
fn identical_untracked_file_is_taken_in_on_first_move() {
    let m = TreeFixture::new();
    write(&m.f, &m.folder, RESOLVED, b"base\n");
    write(&m.f, &m.folder, ADDED, b"added at new\n");
    caller_move(&m.f, &m.folder, &m.old, &m.new, true, None).unwrap();
    assert_eq!(m.branch(), Some(m.new.clone()));
}

#[test]
fn a_local_edit_is_step_refused_with_the_index_at_t_and_the_branch_unmoved() {
    let m = TreeFixture::new();
    write(&m.f, &m.folder, ZONE, b"local edit on the zone path\n");
    let start = m.log().len();
    let before = refs(m.f.git);
    let record_file = record_path(&m.f.git.git_dir(&m.folder).unwrap());
    let record = m.f.files.read(&record_file).unwrap();
    let error = m
        .move_with_tree()
        .expect_err("an edit on a path the zone changed must refuse");
    let HeldLockError::Work(FolderError::MoveRefused { path, paths }) = error else {
        panic!("expected MoveRefused: {error:?}")
    };
    assert_eq!(path, m.folder);
    assert_eq!(paths, vec![PathBuf::from(ZONE)]);
    assert_eq!(m.index_tree(), m.tree);
    assert_eq!(refs(m.f.git), before);
    assert_eq!(m.f.files.read(&record_file).unwrap(), record);
    assert_step_refused(
        &m.log()[start..],
        &m.old,
        &m.new,
        &format!(
            "{} was not moved: local changes are in the way at {}; nothing changed",
            m.folder.display(),
            ZONE
        ),
    );
    assert_eq!(m.branch(), Some(m.old.clone()));
}

#[test]
fn a_receipt_in_the_way_on_the_index_tree_retry_is_taken_in_only_when_the_matcher_names_it() {
    for matched in [true, false] {
        let m = TreeFixture::new();
        let empty = m.f.git.tree_of_files(&[]).unwrap();
        let without_keep =
            m.f.git
                .tree_with_paths_answered(&m.tree, &empty, &[PathBuf::from(KEEP)])
                .unwrap();
        write(&m.f, &m.folder, KEEP, b"receipt local bytes\n");
        let start = m.log().len();
        let answer = move_folder_with_receipts(
            m.f.git,
            folder_log!(m.f),
            &m.folder,
            &m.old,
            &m.new,
            true,
            ACTOR,
            Some(&without_keep),
            &|path: &Path| matched && path == Path::new(KEEP),
            FOLDERS_WAIT,
        );
        if matched {
            answer.unwrap();
            assert_eq!(m.read(KEEP), b"keep\n");
            assert_eq!(m.index_tree(), m.tree_of(&m.new));
            assert_eq!(m.branch(), Some(m.new.clone()));
            assert_move_op(&m.log()[start..], &m.old, &m.new);
        } else {
            let Err(FolderError::MoveRefused { path, paths }) = answer else {
                panic!("expected MoveRefused: {answer:?}")
            };
            assert_eq!(path, m.folder);
            assert_eq!(paths, vec![PathBuf::from(KEEP)]);
            assert_eq!(m.read(KEEP), b"receipt local bytes\n");
            assert_eq!(m.branch(), Some(m.old.clone()));
            assert_step_refused(
                &m.log()[start..],
                &m.old,
                &m.new,
                &format!(
                    "{} was not moved: local changes are in the way at {}; nothing changed",
                    m.folder.display(),
                    KEEP
                ),
            );
        }
    }
}
