// codechi:test zut

use std::path::Path;

use wuji_types::{FolderError, GitError};

use super::{folders_error_report, own_folders_error_report};
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn own_folders_error_report_answers_folder_gone_for_its_own_folder_alone() {
    let own = Path::new("/w/cli");
    let gone = own_folders_error_report("save", &FolderError::Git(GitError::no_folder(own)), own, Vec::new());
    assert_eq!(gone, Report {
        verb: "save".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
        lines: vec!["no folder at /w/cli; nothing changed".to_string()],
        owner: Some("whoever gave the folder".to_string()),
        next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
        fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
    }, "own folder");

    let earlier = vec!["refs/heads/zone/cli moved from a to b".to_string()];
    let after_moves = own_folders_error_report("undo", &FolderError::Git(GitError::no_folder(own)), own, earlier);
    assert_eq!(after_moves, Report {
        verb: "undo".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
        lines: vec![
            "refs/heads/zone/cli moved from a to b".to_string(),
            "no folder at /w/cli; nothing else changed".to_string(),
        ],
        owner: Some("whoever gave the folder".to_string()),
        next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
        fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
    }, "own folder after earlier moves");

    let other = FolderError::Git(GitError::no_folder(Path::new("/w/other")));
    assert_eq!(own_folders_error_report("save", &other, own, Vec::new()), folders_error_report("save", &other));
}
