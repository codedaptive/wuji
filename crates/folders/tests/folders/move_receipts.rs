//! Moving a request folder past untracked files, including a receipt outside its sparse paths.
use super::move_support::{MoveFixture, ACTOR, BRANCH};
use super::sparse_move_fixture::SparseMoveFixture;
use crate::support::{run, write};
use folders::{move_folder_with_receipts, FolderError};
use oplog::{with_lock, HeldLockError, KillPidProbe, LockName};
use std::{fs, panic::catch_unwind, path::{Path, PathBuf}};

#[test]
fn move_folder_with_receipts_handles_untracked_paths_in_the_way() {
    let cases = [
        ("receipt", "kit/zone/receipts/result.json", true),
        ("ordinary file", "kit/zone/ordinary.txt", false),
    ];
    let mut failed = Vec::new();
    for (name, blocked, is_receipt) in cases {
        let result = catch_unwind(|| {
            let m = MoveFixture::new();
            write(&m.f.repo.path, "kit/zone/receipts/result.json", b"new receipt\n");
            write(&m.f.repo.path, "kit/zone/ordinary.txt", b"new ordinary file\n");
            run(&m.f.git, &["add", "--", "kit/zone"]);
            run(&m.f.git, &["commit", "-m", "add paths at new tip"]);
            let new = m.f.git.rev_parse("HEAD").unwrap().unwrap();
            write(&m.folder, blocked, b"untracked local bytes\n");
            let answer = with_lock(&m.f.git, &m.f.common, &LockName::Join("red".into()),
                "move-folder-caller", &KillPidProbe, || {
                    oplog::recover(&m.f.git, &m.f.common).map_err(FolderError::Oplog)?;
                    move_folder_with_receipts(&m.f.git, &m.folder, &m.f.head, &new, true, ACTOR, None,
                        &|path: &Path| path.starts_with("kit/zone/receipts"))
                });
            if is_receipt {
                answer.unwrap();
                assert_eq!(fs::read(m.folder.join(blocked)).unwrap(), b"new receipt\n");
                assert_eq!(run(&m.local, &["write-tree"]),
                    run(&m.f.git, &["rev-parse", &format!("{new}^{{tree}}") ]));
            } else {
                let HeldLockError::Work(FolderError::MoveRefused { path, paths }) = answer.unwrap_err() else {
                    panic!("expected MoveRefused for {name}");
                };
                assert_eq!(path, m.folder);
                assert_eq!(paths, vec![PathBuf::from(blocked)]);
                assert_eq!(fs::read(m.folder.join(blocked)).unwrap(), b"untracked local bytes\n");
            }
        });
        if result.is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

#[test]
fn move_folder_with_receipts_leaves_out_receipt_outside_sparse_paths() {
    let m = SparseMoveFixture::new();
    let receipt = "kit/zone/receipts/result.json";
    write(&m.folder, receipt, b"stale receipt\n");
    with_lock(&m.f.git, &m.f.common, &LockName::Join("red".into()),
        "move-folder-caller", &KillPidProbe, || {
            oplog::recover(&m.f.git, &m.f.common).map_err(FolderError::Oplog)?;
            move_folder_with_receipts(&m.f.git, &m.folder, &m.f.head, &m.new, true, ACTOR, None,
                &|path: &Path| path.starts_with("kit/zone/receipts"))
        }).unwrap();
    assert_eq!(m.f.git.read_ref(BRANCH).unwrap(), Some(m.new.clone()));
    assert!(!m.folder.join(receipt).exists());
}
