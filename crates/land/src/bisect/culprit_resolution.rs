//! The resolution a culprit's landing was made with, read from the repository's op log.
//! No unit test: it reads the op log file; resolution_of_landing_tests covers the choice of record. Covered by
//! landing_zit's resolution.rs cases resolved_landing_records_tree_state_op_and_attribution and
//! plain_merge_landing_has_no_resolution.

use gitio::{Git, GitError, Oid};
use oplog::OplogError;

use super::{resolution_of_landing, BisectError};

/// The commit the newest done `land` op ending at `commit` records as its resolution; None when that op
/// records none or the log holds no such op; a recorded value that is not a commit id is a Git refusal. Reads only.
///
/// BisectError has no op log variant (cli matches it exhaustively), so a non-git op log failure is a Git refusal.
pub fn culprit_resolution(git: &Git, commit: &Oid) -> Result<Option<Oid>, BisectError> {
    let common = git.common_dir().map_err(BisectError::Git)?;
    let log = oplog::read_valued_log(&common).map_err(|error| match error {
        OplogError::Git(e) => BisectError::Git(e),
        other => BisectError::Git(GitError::refusal(Vec::new(), format!("reading the op log failed: {other}"))),
    })?;
    resolution_of_landing(&log.records, commit).map_err(BisectError::Git)
}
