//! RefreshFacts: what `ccwuji folder refresh` reads under the join-<zone> lock before it changes anything.
//! A bare type; run_folder_refresh's integration tests exercise it.

use std::path::Path;
use std::time::Duration;

use folders::{FolderRecord, RecordedBase};
use gitio::Git;
use wuji_types::{Oid, OpRecord};

/// The zone folder at `folder` with its `record` as read before the lock, the op log's `records`, zone/<zone>'s
/// `tip` (read once), the partner merge the record says the folder stands on or is moving onto (`merge`), and how
/// long setting its paths waits for a held `folders` lock (`folders_wait`, the context's).
pub(crate) struct RefreshFacts<'a> {
    pub git: &'a Git,
    pub folder: &'a Path,
    pub record: &'a FolderRecord,
    pub records: Vec<OpRecord>,
    pub tip: Oid,
    pub merge: Option<RecordedBase>,
    pub folders_wait: Duration,
}
