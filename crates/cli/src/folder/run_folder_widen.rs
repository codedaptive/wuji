use wuji_system::System;
use std::path::Path;

use folders::widen_waiting;

use super::{cone_verb_error, run_cone_verb};
use crate::with_op_log;
use crate::lock::folder_wait;
use crate::report::Report;
use crate::shell::ShellContext;

pub fn run_folder_widen(context: &ShellContext, cwd: &Path, path: &Path, paths: &[String]) -> Report {
    run_cone_verb(context, cwd, path, "widen", &|git, folder| {
        with_op_log(git, &folder.common, |log| {
            widen_waiting(git, log, &System, &folder.toplevel, paths, folder_wait(context.folders_wait))
        })
        .map_err(|error| cone_verb_error("widen", &error, &folder.record.kind))
    })
}
