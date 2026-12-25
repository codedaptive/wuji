use crate::{ZoneMove, ZoneReplayPause};
use std::path::PathBuf;
use crate::Oid;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZoneResolved {
    FilesWritten { written: Vec<PathBuf>, skipped: Vec<PathBuf>, gitlinks: Vec<PathBuf> },
    Paused { pause: ZoneReplayPause, not_replayed: Vec<Oid> },
    Moved { zone_move: ZoneMove, folder_tree: Oid, not_replayed: Vec<Oid> },
}
