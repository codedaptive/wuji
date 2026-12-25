use std::path::PathBuf;
use std::time::Duration;

use gitio::Git;
use wuji_types::OpRecord;

use super::{restore_move_refusal_report, restore_move_refused, FolderOnRef};
use verbs::config::Config;
use crate::folder::move_folder_with_config;
use verbs::report::Report;

#[allow(clippy::too_many_arguments, reason = "each input is a distinct fact of the move or landing")]
pub fn move_restored_folders<L: wuji_api::LogOps>(
    git: &Git,
    log: &L,
    config: &Config,
    needing: &[&FolderOnRef],
    op_id: &str,
    record: &OpRecord,
    actor: &str,
    folders_wait: Duration,
) -> Result<Vec<PathBuf>, Report> {
    let mut moved = Vec::new();
    for folder in needing {
        let Some(m) = record.moves.iter().find(|m| m.refname == folder.refname) else {
            continue;
        };
        let Some(old) = &m.old else {
            return Err(restore_move_refusal_report(
                op_id,
                &moved,
                &folder.path,
                &folder.refname,
                "its ref did not exist before the restore, so there is no tip to move it from",
                None,
            ));
        };
        move_folder_with_config(git, log, config, &folder.path, old, &m.new, None, actor, folders_wait)
            .map_err(|error| restore_move_refused(op_id, &moved, &folder.path, &folder.refname, &error))?;
        moved.push(folder.path.clone());
    }
    Ok(moved)
}
