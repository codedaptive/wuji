// codechi:test zut

use std::path::PathBuf;

use wuji_types::FolderError;

use super::{folder_error_report, folder_refusal_outcome};
use crate::report::{ExitCode, OutValue, Report};

#[test]
fn a_folder_removed_meanwhile_is_folder_gone() {
    let error = FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/fix-1") };
    assert_eq!(folder_error_report("widen", &error), Report {
        verb: "folder".to_string(), exit: ExitCode::Refused, outcome: "folder-gone".to_string(),
        lines: vec!["/w/fix-1: the folder was removed before this run's checkout; nothing changed".to_string()],
        owner: None, next: "nothing to do: the folder is gone; ccwuji disk lists the folders that stand".to_string(),
        fields: vec![("folder".to_string(), OutValue::Text("/w/fix-1".to_string()))],
    }, "removed meanwhile");
}

#[test]
fn only_a_folder_removed_meanwhile_is_folder_gone() {
    let rows = [
        (FolderError::RemovedMeanwhile { folder: PathBuf::from("/w/fix-1") }, "folder-gone"),
        (FolderError::CheckoutFolder { path: PathBuf::from("/w/fix-1") }, "refused"),
        (FolderError::ZoneBranchMissing { branch: "zone/core".to_string() }, "refused"),
        (FolderError::PartlyRemoved { path: PathBuf::from("/w/fix-1"), left: vec![PathBuf::from(".git"), PathBuf::from("build")] }, "failed"),
    ];
    for (error, outcome) in rows {
        assert_eq!(folder_refusal_outcome(&error), outcome, "{error:?}");
    }
}
