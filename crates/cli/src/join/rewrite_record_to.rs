use wuji_system::System;
use folders::{rewrite_request_base, Folders};
use verbs::folder::folder_error_why_for;
use verbs::report::{failure_report, with_moved_first, Report};
use verbs::request_base::read_request_base;
use wuji_types::{Oid, RecordedBase};

use super::{rewrite_refusal, RequestRun};
use crate::with_op_log;

pub(crate) fn rewrite_record_to(
    run: &RequestRun,
    verb: &str,
    base: Result<Option<RecordedBase>, String>,
    done: Option<&str>,
    moved: Option<&str>,
) -> Result<(), Report> {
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
        return Ok(());
    };
    let recorded = with_op_log(&run.git, &run.folder.common, |log| {
        read_request_base(&Folders::new(&run.git, log, &System), run.folder)
    });
    if recorded.map_err(|why| not_rewritten(Some(&base.base), why))? == base {
        return Ok(());
    }
    rewrite_request_base(&run.git, &System, folder, &base).map_err(|error| {
        rewrite_refusal(not_rewritten(Some(&base.base), folder_error_why_for(&error, true).join("; ")), &error)
    })?;
    Ok(())
}
