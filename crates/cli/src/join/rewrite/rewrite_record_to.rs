use folders::Folders;
use verbs::report::{Holder, Report};
use verbs::request_base::BaseReadError;
use wuji_api::FileSystem;
use wuji_types::RecordedBase;

use super::{rewrite_base_record::rewrite_base_record, rewrite_failure_report};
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
    let Some(base) = base.map_err(|why| {
        rewrite_failure_report(verb, &run.folder.toplevel, earlier, done, None, BaseReadError::Failed(why))
    })?
    else {
        return Ok(false);
    };
    with_op_log(&run.git, &run.folder.common, |log| {
        let folders = Folders::new(&run.git, log, fs);
        rewrite_base_record(&folders, fs, run.folder, Holder::of(&run.target), verb, &base, earlier, done)
    })
}
