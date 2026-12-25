//! Who owns the thing a folders refusal is about (SPEC-cli 01 "Output": a refusal says who owns the thing). The one
//! source the builders that print folder_error_why's or folder_error_why_for's texts take their owner from
//! (folder_error_report, move_refusal_report, rewrite_refusal, sweep_build_failure_report, folders_error_report
//! and move_integration_folder), and the not-a-folder refusals of run_folder_remove, cone_not_a_folder,
//! refresh_not_a_folder and restore_move_refused.

use wuji_types::FolderError;

/// The zone's coordinator for a missing zone branch or a zone's standing folder; this request for a folder not
/// joined, or for a NotAFolder where `own_folder` (the verb's folder is this request's or an attempt's, or the path
/// `ccwuji folder remove` was given; it has no worktree, no Wuji record, no branch, or its HEAD is on another
/// branch); whoever put the path there for any other NotAFolder (a path that is not this request's or an attempt's
/// folder); whoever runs this machine for disk under the floor; the agent working in the folder that has the branch
/// checked out. None for every other variant.
pub fn folder_error_owner(error: &FolderError, own_folder: bool) -> Option<String> {
    let owner = match error {
        FolderError::ZoneBranchMissing { .. } | FolderError::ZoneFolder { .. } => "the zone's coordinator".to_string(),
        FolderError::NotAFolder { .. } if own_folder => "this request".to_string(),
        FolderError::NotAFolder { path, .. } => format!("whoever put {} there", path.display()),
        FolderError::BelowFloor(_) => "whoever runs this machine".to_string(),
        FolderError::BranchCheckedOut { path, .. } => format!("the agent working in {}", path.display()),
        FolderError::NotJoined { .. } => "this request".to_string(),
        _ => return None,
    };
    Some(owner)
}
