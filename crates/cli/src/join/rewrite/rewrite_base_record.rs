use verbs::context::FolderContext;
use verbs::folder::folder_error_why_for;
use verbs::report::{Holder, Report};
use verbs::request_base::{read_base_of, BaseReadError};
use wuji_api::{FileSystem, FolderRecords};
use wuji_types::{ListedRecord, Oid, RecordedBase};

use super::{rewrite_failure_report, rewrite_refusal};
use crate::folder::own_folder_gone;

#[allow(clippy::too_many_arguments)]
pub(super) fn rewrite_base_record<R: FolderRecords + ?Sized>(
    records: &R,
    fs: &dyn FileSystem,
    folder: &FolderContext,
    holder: Holder,
    verb: &str,
    base: &RecordedBase,
    earlier: &[String],
    done: Option<&str>,
) -> Result<bool, Report> {
    let toplevel = &folder.toplevel;
    let not_rewritten = |onto: Option<&Oid>, error: BaseReadError| {
        rewrite_failure_report(verb, toplevel, earlier, done, onto, error)
    };
    let current = read_base_of(records, fs, folder).map_err(|error| not_rewritten(Some(&base.base), error))?;
    if current == *base {
        return Ok(false);
    }
    let rewritten = match &folder.record {
        ListedRecord::Folder(_) => records.rewrite_request_base(toplevel, base).map(drop),
        ListedRecord::Checkout(_) => records.rewrite_checkout_base(toplevel, &base.base).map(drop),
    };
    rewritten.map(|()| true).map_err(|error| {
        let before = earlier.iter().cloned().chain(done.map(str::to_string)).collect();
        own_folder_gone(verb, &error, toplevel, before).unwrap_or_else(|| {
            let why = BaseReadError::Failed(folder_error_why_for(&error, true).join("; "));
            rewrite_refusal(not_rewritten(Some(&base.base), why), &error, holder)
        })
    })
}
