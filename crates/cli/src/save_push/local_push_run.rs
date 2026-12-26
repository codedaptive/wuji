use std::path::PathBuf;

use gitio::Git;
use verbs::context::branch_short_name;
use verbs::report::{Holder, Report};
use wuji_api::{GitFolder, GitRefs};
use wuji_types::SnapshotTarget;

use super::{read_failure_report, unsaved_paths, PushRun};
use crate::join::{finish_pending_move, RequestRun};
use crate::save::{save_local, save_rule_for, save_step_failure, whole_tree_save_rule};
use crate::record_for_verb;
use crate::status::missing_branch_report;

const VERB: &str = "save-push";

pub(crate) fn local_push_run(
    run: &RequestRun,
    log: &oplog::Log<'_, Git>,
    args: Option<(&str, Vec<PathBuf>)>,
    remote: &str,
) -> Result<Result<PushRun, Report>, Report> {
    let refname = &run.request_ref;
    let checkout = match &run.target {
        SnapshotTarget::Request { .. } => None,
        SnapshotTarget::Checkout { .. } => Some(branch_short_name(refname).to_string()),
    };
    let (tip, local, finished) = match args {
        Some((sentence, named)) => {
            let refuse = run.config.save_refuse.as_deref();
            let rule = match &run.target {
                SnapshotTarget::Request { .. } => save_rule_for(record_for_verb(VERB, run.folder)?, refuse, &named),
                SnapshotTarget::Checkout { .. } => whole_tree_save_rule(refuse, &named),
            };
            let local = save_local(run, log, sentence, &rule)?;
            (local.saved.commit.clone(), Some(local), None)
        }
        None => {
            let (finished, _) = finish_pending_move(run, log, VERB, &[], &|error| {
                save_step_failure(&error, None, Holder::of(&run.target), Some(&run.folder.toplevel))
            })?;
            match run.git.read_ref(refname) {
                Ok(Some(tip)) => (tip, None, finished),
                Ok(None) => return Err(missing_branch_report(VERB, refname, false, Holder::of(&run.target))),
                Err(error) => {
                    let why = error.to_string();
                    return Ok(Err(read_failure_report(
                        None,
                        finished.as_ref(),
                        checkout.as_deref(),
                        None,
                        remote,
                        refname,
                        &why,
                    )));
                }
            }
        }
    };
    let paths = match run.git.status_paths(&run.folder.toplevel) {
        Ok(paths) => paths,
        Err(error) => {
            let why = error.to_string();
            return Ok(Err(read_failure_report(
                local.as_ref(),
                finished.as_ref(),
                checkout.as_deref(),
                Some(&tip),
                remote,
                refname,
                &why,
            )));
        }
    };
    Ok(Ok(PushRun {
        local,
        finished,
        checkout,
        remote: remote.to_string(),
        refname: refname.clone(),
        tip,
        unsaved: unsaved_paths(&paths, &run.settings.excludes),
    }))
}
