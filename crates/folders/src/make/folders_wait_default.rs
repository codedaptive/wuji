//! The wait the plain folder entry points give a held folders lock.

use std::time::Duration;

/// How long a plain entry point (make_request_folder, make_zone_folder and the others that take `folders`) waits
/// for a folders lock held by a live process before refusing it as FolderError::Lock. 120 s is SPEC-folders "The
/// folders wait": the plain forms' default, the same 120 s oplog's with_lock waits, so a make queued behind another
/// make waits it out instead of failing.
pub(crate) const FOLDERS_WAIT_DEFAULT: Duration = Duration::from_secs(120);
