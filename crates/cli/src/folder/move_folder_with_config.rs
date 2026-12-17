use std::path::Path;
use std::time::Duration;

use folders::{move_folder_with_receipts, FolderError};
use gitio::{Git, Oid};
use oplog::KillPidProbe;

use crate::config::{with_receipts, Config};

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub(crate) fn move_folder_with_config(
    git: &Git,
    config: &Config,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    index_tree: Option<&Oid>,
    actor: &str,
    folders_wait: Duration,
) -> Result<(), FolderError> {
    with_receipts(config, |receipts| {
        move_folder_with_receipts(
            git,
            folder,
            old,
            new,
            true,
            actor,
            index_tree,
            receipts.0,
            &KillPidProbe,
            folders_wait,
        )
    })
}
