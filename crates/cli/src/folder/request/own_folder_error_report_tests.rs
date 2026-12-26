// codechi:test zut

use std::path::{Path, PathBuf};

use wuji_types::{FolderError, GitError};

use super::own_folder_error_report;
use verbs::folder::folder_error_report;
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn own_folder_error_report_answers_folder_gone_for_its_own_folder_alone() {
    let own = Path::new("/w/cli");
    let gone = own_folder_error_report("request", &FolderError::Git(GitError::no_folder(own)), own);
    assert_eq!(gone, Report {
        verb: "folder".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
        lines: vec!["no folder at /w/cli; nothing changed".to_string()],
        owner: Some("whoever gave the folder".to_string()),
        next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand".to_string(),
        fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
    }, "own folder");

    let rows = [
        ("another folder", FolderError::Git(GitError::no_folder(Path::new("/w/other")))),
        ("removed meanwhile", FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/cli") }),
    ];
    for (name, error) in rows {
        assert_eq!(own_folder_error_report("request", &error, own), folder_error_report("request", &error), "{name}");
    }
}
