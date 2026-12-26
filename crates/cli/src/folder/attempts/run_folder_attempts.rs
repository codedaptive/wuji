use std::path::{Path, PathBuf};

use folders::make_attempts_waiting;
use gitio::Git;
use verbs::args::{usage_report, UsageError};
use verbs::config::Config;
use verbs::context::context_report;
use verbs::lock::locked_act_waiting;
use verbs::opkey::op_key;
use verbs::report::{failure_report, Report};
use wuji_types::{attempt_path, FolderRecord, LockName};

use crate::folder::{
    attempts_dir, attempts_made_report, attempts_stopped_report, folder_setup_for, request_folder_refusal,
};
use crate::lock::{folder_wait, wait_notice};
use crate::moot::note_recovered;
use crate::shell::ShellContext;
use crate::{record_for_verb, with_op_log};

const VERB: &str = "folder";

pub fn run_folder_attempts(context: &ShellContext, config: &Config, cwd: &Path, n: u32, dir: &Path) -> Report {
    let folder = match crate::folder_context_at(cwd) {
        Ok(folder) => folder,
        Err(error) => return context_report(VERB, &error),
    };
    let record = match record_for_verb(VERB, &folder) {
        Ok(record) => record,
        Err(refusal) => return refusal,
    };
    if let Some(refusal) = request_folder_refusal("folder attempts <n> <dir>", record) {
        return refusal;
    }
    let Some(request) = record.request.as_deref() else {
        return failure_report(VERB, "the request folder's record names no request");
    };
    let dir = match attempts_dir(&folder.toplevel, dir) {
        Ok(dir) => dir,
        Err(reason) => {
            return usage_report(&UsageError { verb: Some(VERB.to_string()), reason, json: context.args.json })
        }
    };
    let zone = &record.zone;
    let git = Git::new(&folder.toplevel);
    let paths: Vec<String> =
        record.work_order_paths.iter().chain(&record.needed_paths).cloned().collect();
    let key = op_key(context.args.key.as_deref(), "folder-attempts", &dir, &[]);
    let lock = LockName::Join(zone.clone());
    with_op_log(&git, &folder.common, |log| {
        note_recovered(locked_act_waiting(log, &lock, &key, context.join_wait(), &wait_notice, VERB, None, || {
            let setup = folder_setup_for(&git, dir.clone(), config, &context.actor);
            let records =
                make_attempts_waiting(&setup, log, zone, request, &paths, n, folder_wait(context.folders_wait))
                    .map_err(|stopped| attempts_stopped_report(&dir, n, &stopped))?;
            let made: Vec<(PathBuf, FolderRecord)> =
                (1..).zip(records).map(|(k, record)| (attempt_path(&dir, k), record)).collect();
            Ok(attempts_made_report(&dir, &made))
        }))
    })
    .unwrap_or_else(|report| report)
}

