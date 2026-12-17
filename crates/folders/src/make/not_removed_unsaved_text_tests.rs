// codechi:test zut
//! The NotRemovedUnsaved text, through FolderError's Display: the folder, unsaved work or each file the size cap
//! refused, and the next step.

use std::path::PathBuf;

use super::FolderError;

fn text(err: FolderError) -> String {
    err.to_string()
}

#[test]
fn not_removed_unsaved_with_no_refused_file_says_save() {
    let err = FolderError::NotRemovedUnsaved {
        path: PathBuf::from("/wt/a"),
        refused: vec![],
        cap: Some(1048576),
    };
    assert_eq!(
        text(err),
        "/wt/a holds work that is not saved; the folder was not removed; next step: have the folder's agent run \
         ccwuji save, then repeat"
    );
}

#[test]
fn not_removed_unsaved_names_the_refused_files_and_the_cap() {
    let err = FolderError::NotRemovedUnsaved {
        path: PathBuf::from("/wt/a"),
        refused: vec![PathBuf::from("big.bin"), PathBuf::from("data/huge.tar")],
        cap: Some(1048576),
    };
    assert_eq!(
        text(err),
        "/wt/a holds files the snapshot size cap (1048576 bytes) refused: big.bin, data/huge.tar; they are in no \
         snapshot, so the folder was not removed; next step: have the folder's agent move or delete them and run \
         ccwuji save, then repeat"
    );
}

#[test]
fn not_removed_unsaved_with_no_cap_leaves_the_cap_out() {
    let err = FolderError::NotRemovedUnsaved {
        path: PathBuf::from("/wt/a"),
        refused: vec![PathBuf::from("big.bin")],
        cap: None,
    };
    assert_eq!(
        text(err),
        "/wt/a holds files the snapshot size cap refused: big.bin; they are in no snapshot, so the folder was not \
         removed; next step: have the folder's agent move or delete them and run ccwuji save, then repeat"
    );
}
