// codechi:test zit
use super::move_support::{assert_move_op, assert_step_refused, MoveFixture, ACTOR, BRANCH};
use crate::support::{commit_paths, folder_log, write};
use crate::FOLDERS_WAIT;
use folders::move_folder_with_receipts;
use wuji_types::FolderError;
use std::path::{Path, PathBuf};
use wuji_api::{FileSystem, GitFolder, GitObjects, GitRefs};

const RECEIPT: &str = "kit/zone/receipts/result.json";
const ORDINARY: &str = "kit/zone/ordinary.txt";

#[test]
fn a_matched_receipt_tracked_at_old_and_absent_from_the_index_and_new_is_deleted() {
    let m = MoveFixture::new();
    let (dropped, added) = (Path::new("kit/zone/conflict"), Path::new("kit/zone/new"));
    let empty = m.f.git.tree_of_files(&[]).unwrap();
    let without_dropped = m.f.git.tree_with_paths_answered(&m.f.head, &empty, &[dropped.into()]).unwrap();
    m.f.git.set_index(&m.folder, &without_dropped).unwrap();
    write(&m.f, &m.folder, "kit/zone/conflict", b"rewritten receipt\n");
    write(&m.f, &m.folder, "kit/zone/new", b"untracked receipt\n");
    let start = m.log().len();
    move_folder_with_receipts(
        m.f.git, folder_log!(m.f), &m.folder, &m.f.head, &m.new, true, ACTOR, None,
        &|path: &Path| path == dropped || path == added, FOLDERS_WAIT,
    ).unwrap();
    m.assert_moved();
    assert_move_op(&m.log()[start..], &m.f.head, &m.new);
}

#[test]
fn move_folder_with_receipts_handles_untracked_paths_in_the_way() {
    let cases = [
        ("receipt", true, false),
        ("ordinary file", false, true),
        ("receipt and ordinary file", true, true),
    ];
    for (name, has_receipt, has_ordinary) in cases {
        let m = MoveFixture::new();
        let new = commit_paths(m.f.git, &m.f.head, &[
            (RECEIPT, Some(b"new receipt\n")), (ORDINARY, Some(b"new ordinary file\n")),
        ], "add paths at new tip");
        if has_receipt { write(&m.f, &m.folder, RECEIPT, b"untracked local bytes\n"); }
        if has_ordinary { write(&m.f, &m.folder, ORDINARY, b"untracked local bytes\n"); }
        let start = m.log().len();
        let answer = move_folder_with_receipts(
            m.f.git, folder_log!(m.f), &m.folder, &m.f.head, &new, true, ACTOR, None,
            &|path: &Path| path.starts_with("kit/zone/receipts"), FOLDERS_WAIT,
        );
        if has_ordinary {
            let Err(FolderError::MoveRefused { path, paths }) = answer else {
                panic!("{name}: expected MoveRefused: {answer:?}")
            };
            assert_eq!(path, m.folder, "{name}");
            assert_eq!(paths, vec![PathBuf::from(ORDINARY)], "{name}");
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.f.head.clone()), "{name}");
            assert_eq!(m.f.files.read(&m.folder.join(ORDINARY)).unwrap().unwrap(), b"untracked local bytes\n", "{name}");
            assert!(m.f.files.entry(&m.folder.join(RECEIPT)).unwrap().is_none(), "{name}");
            assert_step_refused(&m.log()[start..], &m.f.head, &new,
                &format!("{} was not moved: local changes are in the way at {ORDINARY}; nothing changed", m.folder.display()));
        } else {
            answer.unwrap();
            assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(new.clone()), "{name}");
            assert_move_op(&m.log()[start..], &m.f.head, &new);
        }
    }
}
