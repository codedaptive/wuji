use std::path::{Path, PathBuf};

use folders::make_attempts_waiting;
use folders::plan::attempt_path;
use folders::FolderRecord;
use gitio::Git;
use oplog::KillPidProbe;
use wuji_types::LockName;

use super::{
    attempts_dir, attempts_made_report, attempts_stopped_report, folder_setup_for, request_folder_refusal,
};
use crate::args::{usage_report, UsageError};
use crate::config::Config;
use crate::context::{context_report, read_folder_context};
use crate::lock::{folder_wait, locked_act_waiting};
use crate::opkey::op_key;
use crate::report::{failure_report, Report};
use crate::shell::ShellContext;
use crate::with_op_log;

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
        let records = with_op_log(&git, &folder.common, |log| {
            make_attempts_waiting(&setup, log, zone, request, &paths, n, folder_wait(context.folders_wait))
        })
        .map_err(|stopped| attempts_stopped_report(&dir, n, &stopped))?;
        let made: Vec<(PathBuf, FolderRecord)> =
            (1..).zip(records).map(|(k, record)| (attempt_path(&dir, k), record)).collect();
        Ok(attempts_made_report(&dir, &made))
    })
    .unwrap_or_else(|report| report)
}

