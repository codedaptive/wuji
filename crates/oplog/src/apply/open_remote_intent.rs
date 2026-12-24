use std::path::Path;
use wuji_types::{Op, RemoteIntentOutcome};
use crate::OplogError;

pub fn open_remote_intent<G: ?Sized + wuji_api::GitRefs>(
    git: &G,
    common: &Path,
    op: &Op,
    remote: &str,
) -> Result<RemoteIntentOutcome, OplogError> {
    super::open_remote_intent_in(git, oplog_files::Files::at(common).store(), op, remote)
}
