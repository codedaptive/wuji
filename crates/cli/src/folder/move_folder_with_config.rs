//! move_folder_with_config: a folder moved between two tips by folders' move_folder_with_receipts with the config's
//! receipts, for the verbs that move a folder after its branch moved.
//! No sibling test: it only forwards to config::with_receipts and folders::move_folder_with_receipts; its callers'
//! tests cover it.

use std::path::Path;

use folders::{move_folder_with_receipts, FolderError};
use gitio::{Git, Oid};

use crate::config::{with_receipts, Config};

/// The folder moved from `old` to `new` by folders::move_folder_with_receipts with saved true (the caller has saved the
/// folder, or it is not an agent's folder), `index_tree` passed through, and `config`'s receipts (with_receipts): an
/// untracked receipt in the way is overwritten, anything else refuses.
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
        move_folder_with_receipts(git, folder, old, new, true, actor, index_tree, receipts.0)
    })
}
