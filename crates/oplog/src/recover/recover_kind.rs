//! Settles the open intents of one kind, as recover settles any intent, and leaves the rest open; the whole pass
//! runs under the log's own lock `oplog`.
//! No unit test (it takes a real lock file, runs git and reads and appends the log). Its parts:
//! intents_of_kind_tests, decide_recovery_tests, recovery_close_valued_tests, settled_or_first_error_tests. Whole:
//! tests/oplog/rename_kill.rs rename_kill_repeat_settles_only_rename_intents.

use std::path::Path;

use gitio::Git;

use super::{intents_of_kind, recoverable_intents, settle_intent, settled_or_first_error};
use crate::apply::hold_oplog;
use crate::store::{read_marked_log, OpRecord, OplogError};

/// Settles each open, unmarked intent of `kind` and leaves every other open intent as it is. The closing
/// records appended, in log order; after settling every other intent of `kind`, the first error met. It holds
/// `oplog` (holder key `recover-<kind>`) from reading the log to the last closing record; a held `oplog` is
/// waited for up to the bound, then refused as OplogError::Lock with nothing written.
pub(crate) fn recover_kind(git: &Git, common: &Path, kind: &str) -> Result<Vec<OpRecord>, OplogError> {
    hold_oplog(common, &format!("recover-{kind}"), || {
        let results = intents_of_kind(recoverable_intents(&read_marked_log(common)?.records), kind)
            .iter()
            .map(|intent| settle_intent(git, common, intent))
            .collect();
        settled_or_first_error(results)
    })
}
