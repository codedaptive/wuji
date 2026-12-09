//! ZoneResolved: what one run of resolve_zone_replay did. A declaration only; tests/after_publish_zit (resolving.rs)
//! exercises each answer.

use crate::after_publish::{ZoneMove, ZoneReplayPause};
use gitio::Oid;
use std::path::PathBuf;

/// FilesWritten: the first run wrote the paused replay's conflicted files, with markers, into the zone folder:
/// `written` those the conflicted tree has a file version of, `skipped` those it lacks (rename/rename), `gitlinks`
/// the conflicted submodules, none of which is written. Paused: the continued replay conflicted again; the new pause
/// was written and nothing moved. Moved: one op moved the zone (`zone_move` is ZoneMove::Moved) and its replay
/// records, and the state was removed; `folder_tree` is the tree of the tip the pause read with every path resolved
/// in this replay, all rounds, taken from the folder's tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ZoneResolved {
    FilesWritten { written: Vec<PathBuf>, skipped: Vec<PathBuf>, gitlinks: Vec<PathBuf> },
    Paused(ZoneReplayPause),
    Moved { zone_move: ZoneMove, folder_tree: Oid },
}
