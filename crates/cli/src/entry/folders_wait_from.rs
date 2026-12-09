//! folders_wait_from: how long a verb waits for a held `folders` lock, read from the binary's
//! WUJI_FOLDERS_WAIT_SECS (SPEC-oplog, locks). Unit test: entry/folders_wait_from_tests.

use std::ffi::OsStr;
use std::time::Duration;

use crate::lock::FOLDERS_WAIT_DEFAULT;

/// `value` as whole seconds: a whole number is a non-empty run of ASCII digits only. A run too large for a u64 is
/// u64::MAX seconds; that cannot overflow, because oplog compares the time already waited against the bound
/// (acquire_waiting, decide_lock_wait) and never adds the bound to an Instant. None, non-UTF-8, an empty value, a
/// sign, spaces or a fraction is FOLDERS_WAIT_DEFAULT. "0" is zero: a held lock refuses at once.
pub(crate) fn folders_wait_from(value: Option<&OsStr>) -> Duration {
    value
        .and_then(OsStr::to_str)
        .filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(FOLDERS_WAIT_DEFAULT, |digits| Duration::from_secs(digits.parse().unwrap_or(u64::MAX)))
}
