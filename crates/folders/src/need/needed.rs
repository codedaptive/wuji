//! What need_waiting returns: the folder's record after the need, and the paths that call added.

use crate::record::FolderRecord;

/// `record` is the folder's record as it now is. `added` holds the cleaned paths this call put in its needed list,
/// in the order given; a path given and not in `added` was already needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Needed {
    pub record: FolderRecord,
    pub added: Vec<String>,
}
