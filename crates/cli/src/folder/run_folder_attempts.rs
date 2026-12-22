use std::path::{Path, PathBuf};

use folders::make_attempts_waiting;
use folders::plan::attempt_path;
use folders::FolderRecord;
use gitio::Git;
use oplog::{KillPidProbe, LockName};

use super::{
    attempts_dir, attempts_made_report, folder_error_report, folder_setup_for, request_folder_refusal, with_checkout_lines,
};
use crate::args::{usage_report, UsageError};
use crate::config::Config;
use crate::context::{context_report, read_folder_context};
use crate::lock::locked_act_waiting;
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;

const VERB: &str = "folder";

pub fn run_folder_attempts(context: &ShellContext, config: &Config, cwd: &Path, n: u32, dir: &Path) -> Report {
    let folder = match read_folder_context(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    if let Some(refusal) = request_folder_refusal("folder attempts <n> <dir>", &folder.record) {
        return refusal;
    }
    let Some(request) = folder.record.request.as_deref() else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let dir = match attempts_dir(&folder.toplevel, dir) {
        Ok(dir) => dir,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: context.args.json })
        }
    };
    let zone = &folder.record.zone;
    let git = Git::new(&folder.toplevel);
    let paths: Vec<String> =
        folder.record.work_order_paths.iter().chain(&folder.record.needed_paths).cloned().collect();
    let key = op_key(context.args.key.as_deref(), "folder-attempts", &dir, &[]);
    let lock = LockName::Join(zone.clone());
    locked_act_waiting(&git, &folder.common, &lock, &key, context.join_wait(), &KillPidProbe, VERB, None, || {
        let setup = folder_setup_for(&git, dir.clone(), config, &context.actor);
        let records = make_attempts_waiting(&setup, zone, request, &paths, n, context.folders_wait)
            .map_err(|stopped| {
                with_checkout_lines(folder_error_report("attempts", &stopped.refusal), &dir, &stopped.checkouts)
            })?;
        let made: Vec<(PathBuf, FolderRecord)> =
            (1..).zip(records).map(|(k, record)| (attempt_path(&dir, k), record)).collect();
        Ok(attempts_made_report(&dir, &made))
    })
    .unwrap_or_else(|report| report)
}

