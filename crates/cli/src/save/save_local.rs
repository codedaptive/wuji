use gitio::Git;
use verbs::report::{Holder, Report};
use wuji_types::SaveRule;

use super::{commit_save, save_step_failure, SavedLocal};
use crate::join::{finish_pending_move, RequestRun};

pub fn save_local(
    run: &RequestRun,
    log: &oplog::Log<'_, Git>,
    sentence: &str,
    rule: &SaveRule,
) -> Result<SavedLocal, Report> {
    let (finished, finish_wrote) = finish_pending_move(run, log, "save", &[], &|error| {
        save_step_failure(&error, None, Holder::of(&run.target), Some(&run.folder.toplevel))
    })?;
    let (saved, formatted, moved) = commit_save(run, log, sentence, rule, finish_wrote)?;
    Ok(SavedLocal { saved, formatted, finished, moved })
}
