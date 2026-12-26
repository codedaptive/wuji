// codechi:test zut
use std::path::PathBuf;

use wuji_types::FolderError;

use super::folder_error_why_for;

#[test]
fn why_by_whose_folder_it_is() {
    let not_a_folder =
        || FolderError::NotAFolder { path: PathBuf::from("/w/fix-1"), reason: "its HEAD names no branch".to_string() };
    let rows = [
        ("own NotAFolder", not_a_folder(), true, "/w/fix-1 is not a Wuji folder: its HEAD names no branch"),
        (
            "NotAFolder in the way",
            not_a_folder(),
            false,
            "/w/fix-1 is in the way and is not a Wuji folder: its HEAD names no branch",
        ),
        (
            "another variant, own",
            FolderError::NotSaved { path: PathBuf::from("/w/fix-1") },
            true,
            "/w/fix-1 holds work that is not saved",
        ),
    ];
    for (name, error, own_folder, why) in rows {
        assert_eq!(folder_error_why_for(&error, own_folder), vec![why.to_string()], "row {name}");
    }
}
