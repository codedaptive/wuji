use std::path::Path;

use folders::{move_folder_with_receipts, FolderError};
use gitio::{Git, Oid};
use oplog::KillPidProbe;

use crate::config::{with_receipts, Config};
use crate::lock::FOLDERS_WAIT_DEFAULT;

pub(crate) fn move_folder_with_config(
    git: &Git,
    config: &Config,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    index_tree: Option<&Oid>,
    actor: &str,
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
            FOLDERS_WAIT_DEFAULT,
        )
    })
}
