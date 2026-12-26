use wuji_system::System;
use std::path::Path;

use folders::widen_waiting;
use wuji_types::ListedRecord;

use super::{cone_verb_error, run_cone_verb};
use crate::lock::folder_wait;
use verbs::report::Report;
use crate::shell::ShellContext;
use crate::with_op_log;

pub fn run_folder_widen(context: &ShellContext, cwd: &Path, path: &Path, paths: &[String]) -> Report {
    run_cone_verb(context, cwd, path, "widen", &|git, folder| {
        let kind = match &folder.record {
            ListedRecord::Folder(record) => Some(&record.kind),
            ListedRecord::Checkout(_) => None,
        };
        with_op_log(git, &folder.common, |log| {
            widen_waiting(git, log, &System, &folder.toplevel, paths, folder_wait(context.folders_wait))
        })
        .map_err(|error| cone_verb_error("widen", &error, &folder.toplevel, kind))
    })
}
