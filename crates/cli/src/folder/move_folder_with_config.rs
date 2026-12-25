use std::path::Path;
use std::time::Duration;

use folders::move_folder_with_receipts;
use gitio::Git;
use wuji_api::LogOps;
use wuji_types::{FolderError, Oid};

use verbs::config::{with_receipts, Config};
use crate::lock::folder_wait;

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub(crate) fn move_folder_with_config<L: LogOps>(
    git: &Git,
    log: &L,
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
            log,
            folder,
            old,
            new,
            true,
            actor,
            index_tree,
            receipts.0,
            folder_wait(folders_wait),
        )
    })
}
