use std::path::PathBuf;

use verbs::report::{failure_report, Report};
use gitio::Git;
use wuji_api::GitFolder;

use super::{unsaved_paths, PushRun};
use crate::join::{finish_pending_move, RequestRun};
use crate::save::{save_local, save_rule_for, save_step_failure};
use crate::status::ref_tip;

const VERB: &str = "save-push";

pub(crate) fn local_push_run(
    run: &RequestRun,
    log: &oplog::Log<'_, Git>,
    args: Option<(&str, Vec<PathBuf>)>,
    remote: &str,
) -> Result<PushRun, Report> {
    let (tip, local, finished) = match args {
        Some((sentence, named)) => {
            let rule = save_rule_for(&run.folder.record, run.config.save_refuse.as_deref(), &named);
            let local = save_local(run, log, sentence, &rule)?;
            (local.saved.commit.clone(), Some(local), None)
        }
        None => {
            let (finished, _) = finish_pending_move(run, log, VERB, &|error| save_step_failure(&error, None))?;
            (ref_tip(&run.git, &run.request_ref, false, VERB)?, None, finished)
        }
    };
    let paths =
        run.git.status_paths(&run.folder.toplevel).map_err(|error| failure_report(VERB, &error.to_string()))?;
    Ok(PushRun {
        local,
        finished,
        remote: remote.to_string(),
        refname: run.request_ref.clone(),
        tip,
        unsaved: unsaved_paths(&paths),
    })
}
