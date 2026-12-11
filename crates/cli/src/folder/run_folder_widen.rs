//! run_folder_widen: `ccwuji folder widen <folder path> <path>...`, the paths added to a request or zone folder's cone
//! for a run, recording nothing: no needed path and no need line (SPEC-cli 05).
//! No sibling test: it runs folders' widen_waiting through run_cone_verb, whose header names the tests that cover it;
//! cone_verb_error_tests and cone_not_a_folder_tests cover its refusals.

use std::path::Path;

use folders::widen_waiting;
use oplog::KillPidProbe;

use super::{cone_verb_error, run_cone_verb};
use crate::report::Report;
use crate::shell::ShellContext;

/// run_cone_verb with folders' widen_waiting of `paths` on the folder, waiting up to `context.folders_wait` for a held
/// `folders` lock (then busy, exit 4); its refusal (a path not in the repository at the folder's commit is Plan,
/// naming it, nothing changed) is cone_verb_error's for the kind of the record read: a record gone under the lock is
/// cone_not_a_folder's for that kind (SPEC-cli 01), any other refusal folder_error_report's.
pub fn run_folder_widen(context: &ShellContext, cwd: &Path, path: &Path, paths: &[String]) -> Report {
    run_cone_verb(context, cwd, path, "widen", &|git, folder| {
        widen_waiting(git, &folder.toplevel, paths, &KillPidProbe, context.folders_wait)
            .map_err(|error| cone_verb_error("widen", &error, &folder.record.kind))
    })
}
