use crate::{ZoneMove, ZoneReplayPause};
use std::path::PathBuf;
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZoneResolved {
    FilesWritten { written: Vec<PathBuf>, skipped: Vec<PathBuf>, gitlinks: Vec<PathBuf> },
    Paused(ZoneReplayPause),
    Moved { zone_move: ZoneMove, folder_tree: Oid },
}
