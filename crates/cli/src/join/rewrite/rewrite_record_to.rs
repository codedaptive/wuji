use folders::Folders;
use verbs::folder::folder_error_why_for;
use verbs::report::{Holder, Report};
use verbs::request_base::{read_base_of, BaseReadError};
use wuji_api::{FileSystem, FoldersOps};
use wuji_types::{ListedRecord, Oid, RecordedBase};

use super::{rewrite_failure_report, rewrite_refusal};
use crate::folder::own_folder_gone;
use crate::join::RequestRun;
use crate::with_op_log;

pub(crate) fn rewrite_record_to(
    run: &RequestRun,
    fs: &dyn FileSystem,
    verb: &str,
    base: Result<Option<RecordedBase>, String>,
    earlier: &[String],
    done: Option<&str>,
) -> Result<bool, Report> {
    let folder = &run.folder.toplevel;
    let not_rewritten = |onto: Option<&Oid>, error: BaseReadError| {
        rewrite_failure_report(verb, folder, earlier, done, onto, error)
    };
    let Some(base) = base.map_err(|why| not_rewritten(None, BaseReadError::Failed(why)))? else {
        return Ok(false);
    };
    with_op_log(&run.git, &run.folder.common, |log| {
        let folders = Folders::new(&run.git, log, fs);
        let current =
            read_base_of(&folders, fs, run.folder).map_err(|error| not_rewritten(Some(&base.base), error))?;
        if current == base {
            return Ok(false);
        }
        let rewritten = match &run.folder.record {
            ListedRecord::Folder(_) => folders.rewrite_request_base(folder, &base).map(drop),
            ListedRecord::Checkout(_) => folders.rewrite_checkout_base(folder, &base.base).map(drop),
        };
        rewritten.map(|()| true).map_err(|error| {
            let before = earlier.iter().cloned().chain(done.map(str::to_string)).collect();
            own_folder_gone(verb, &error, folder, before).unwrap_or_else(|| {
                let why = BaseReadError::Failed(folder_error_why_for(&error, true).join("; "));
                rewrite_refusal(not_rewritten(Some(&base.base), why), &error, Holder::of(&run.target))
            })
        })
    })
}
