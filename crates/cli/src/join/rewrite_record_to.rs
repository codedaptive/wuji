use folders::Folders;
use verbs::folder::folder_error_why_for;
use verbs::report::{failure_report, folder_gone_report, with_moved_first, Holder, Report};
use verbs::request_base::{read_base_of, BaseReadError};
use wuji_api::FoldersOps;
use wuji_system::System;
use wuji_types::{ListedRecord, Oid, RecordedBase};

use super::{rewrite_refusal, RequestRun};
use crate::folder::own_folder_gone;
use crate::with_op_log;

pub(crate) fn rewrite_record_to(
    run: &RequestRun,
    verb: &str,
    base: Result<Option<RecordedBase>, String>,
    done: Option<&str>,
    moved: Option<&str>,
) -> Result<bool, Report> {
    let folder = &run.folder.toplevel;
    let not_rewritten = |onto: Option<&Oid>, why: String| {
        let what = match (done, onto) {
            (Some(done), _) => {
                format!("{done}; the folder record was not rewritten and the folder did not move: {why}")
            }
            (None, Some(onto)) => format!(
                "the folder record of {} was not rewritten to base {onto} and the folder did not move: {why}",
                folder.display()
            ),
            (None, None) => format!(
                "the folder record of {} was not rewritten and the folder did not move: {why}",
                folder.display()
            ),
        };
        let report = failure_report(verb, &what);
        Report { lines: with_moved_first(moved, report.lines), ..report }
    };
    let Some(base) = base.map_err(|why| not_rewritten(None, why))? else {
        return Ok(false);
    };
    with_op_log(&run.git, &run.folder.common, |log| {
        let folders = Folders::new(&run.git, log, &System);
        let earlier = || with_moved_first(moved, done.map(str::to_string).into_iter().collect());
        let current = read_base_of(&folders, &System, run.folder).map_err(|error| match error {
            BaseReadError::Gone => folder_gone_report(verb, folder, earlier()),
            BaseReadError::Failed(why) => not_rewritten(Some(&base.base), why),
        })?;
        if current == base {
            return Ok(false);
        }
        let rewritten = match &run.folder.record {
            ListedRecord::Folder(_) => folders.rewrite_request_base(folder, &base).map(drop),
            ListedRecord::Checkout(_) => folders.rewrite_checkout_base(folder, &base.base).map(drop),
        };
        rewritten.map(|()| true).map_err(|error| {
            own_folder_gone(verb, &error, folder, earlier()).unwrap_or_else(|| {
                let failed = not_rewritten(Some(&base.base), folder_error_why_for(&error, true).join("; "));
                rewrite_refusal(failed, &error, Holder::of(&run.target))
            })
        })
    })
}
