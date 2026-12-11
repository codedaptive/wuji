//! run_folder_widen: `ccwuji folder widen <folder path> <path>...`, the paths added to a request or zone folder's cone
//! for a run, recording nothing: no needed path and no need line (SPEC-cli 05).
//! No sibling test: it runs folders' widen_waiting through run_cone_verb, whose header names the tests that cover it;
//! widen_not_a_folder_tests covers its not-a-folder answers.

use std::path::Path;

use folders::{widen_waiting, FolderError, FolderKind};
use oplog::KillPidProbe;

use super::{folder_error_report, run_cone_verb, widen_not_a_folder};
use crate::report::Report;
use crate::shell::ShellContext;

/// run_cone_verb with folders' widen_waiting of `paths` on the folder, waiting up to `context.folders_wait` for a held
/// `folders` lock (then busy, exit 4); its refusal (a path not in the repository at the folder's commit is Plan,
/// naming it, nothing changed) is folder_error_report's. A path that is not a Wuji folder is widen_not_a_folder's
/// (SPEC-cli 01): a worktree with no Wuji record before the lock is not own, as widen makes no folder; a record gone
/// under the lock is own when the record read before was a request or attempt folder.
pub fn run_folder_widen(context: &ShellContext, cwd: &Path, path: &Path, paths: &[String]) -> Report {
    run_cone_verb(
        context,
        cwd,
        path,
        "widen",
        &|git, folder| {
            widen_waiting(git, &folder.toplevel, paths, &KillPidProbe, context.folders_wait).map_err(|error| {
                match &error {
                    FolderError::NotAFolder { path, reason } => widen_not_a_folder(
                        path,
                        reason,
                        matches!(folder.record.kind, FolderKind::Request | FolderKind::Attempt(_)),
                    ),
                    _ => folder_error_report("widen", &error),
                }
            })
        },
        Some(&|toplevel| widen_not_a_folder(toplevel, "the worktree has no Wuji record", false)),
    )
}
