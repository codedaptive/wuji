use gitio::{Git, Oid};

use super::{done_remove, recorded_kept, remove_key, repeat_step_for, ContentOn, RepeatStep};
use crate::make::FolderError;

pub(crate) fn recorded_removed(
    git: &Git,
    head: &str,
    tip: &Oid,
) -> Result<Option<Option<ContentOn>>, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let Some(done) = done_remove(&common, &remove_key(head, tip))? else {
        return Ok(None);
    };
    let now = git.read_ref(head).map_err(FolderError::Git)?;
    if repeat_step_for(now.as_ref(), tip) != RepeatStep::Removed {
        return Ok(None);
    }
    Ok(Some(recorded_kept(&done.record.op_id, &done.record.moves, &done.values)?.map(|kept| kept.on)))
}
