use wuji_api::{GitRefs, LogOps};
use wuji_types::Oid;

use super::{done_remove, recorded_kept, remove_key, repeat_step_for, ContentOn, RepeatStep};
use crate::make::FolderError;

pub(crate) fn recorded_removed<G: GitRefs + ?Sized, L: LogOps + ?Sized>(
    git: &G,
    log: &L,
    head: &str,
    tip: &Oid,
) -> Result<Option<Option<ContentOn>>, FolderError> {
    let Some(done) = done_remove(log, &remove_key(head, tip))? else {
        return Ok(None);
    };
    let now = git.read_ref(head).map_err(FolderError::Git)?;
    if repeat_step_for(now.as_ref(), tip) != RepeatStep::Removed {
        return Ok(None);
    }
    Ok(Some(recorded_kept(&done.record.op_id, &done.record.moves, &done.values)?.map(|kept| kept.on)))
}
