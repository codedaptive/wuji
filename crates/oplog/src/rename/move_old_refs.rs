use std::path::Path;
use wuji_types::ApplyOutcome;
use crate::{PidProbe, RenameError};

pub fn move_old_refs<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    common: &Path,
    actor: &str,
    pids: &dyn PidProbe,
) -> Result<Option<ApplyOutcome>, RenameError> {
    super::move_old_refs_in(git, wuji_api::OplogStore { pids, ..oplog_files::Files::at(common).store() }, actor, oplog_files::old_folder_left(common))
}
