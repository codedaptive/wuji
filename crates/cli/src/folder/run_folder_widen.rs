//! run_folder_widen: `ccwuji folder widen <folder path> <path>...`, the paths added to a request or zone folder's cone
//! for a run, recording nothing: no needed path and no need line (SPEC-cli 05).
//! No sibling test: it runs folders' widen through run_cone_verb, whose header names the tests that cover it.

use std::path::Path;

use folders::widen;
use oplog::KillPidProbe;

use super::{folder_error_report, run_cone_verb};
use crate::report::Report;
use crate::shell::ShellContext;

/// run_cone_verb with folders' widen of `paths` on the folder; its refusal (a path not in the repository at the
/// folder's commit is Plan, naming it, nothing changed) is folder_error_report's.
pub fn run_folder_widen(context: &ShellContext, cwd: &Path, path: &Path, paths: &[String]) -> Report {
    run_cone_verb(context, cwd, path, "widen", &|git, folder| {
        widen(git, &folder.toplevel, paths, &KillPidProbe).map_err(|error| folder_error_report("widen", &error))
    })
}
