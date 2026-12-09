//! FOLDERS_WAIT_DEFAULT: the folders-lock bound the binary waits when it is given none (SPEC-oplog, locks).
//! Unit test: lock/folders_wait_default_tests.

use std::time::Duration;

/// The bound a verb waits for a held `folders` lock when the binary is given none: 120 seconds, as SPEC-oplog gives
/// it (WO-oplog-3).
pub(crate) const FOLDERS_WAIT_DEFAULT: Duration = Duration::from_secs(120);
