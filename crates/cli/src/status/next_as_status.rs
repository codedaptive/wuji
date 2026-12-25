//! next_as_status: the next step `ccwuji status` would give for a run's folder, for a verb that ends with nothing to
//! do (undo with nothing to undo, absorb with nothing to absorb or after it folded everything) or, for save, in an
//! attempt folder.
//! No unit test: it reads the folder with read_status (git and files); attempt_status_next_tests and
//! status_next_tests cover the choice, and the integration tests
//! crates/cli/tests/across_kits/undo_save_join_resolve/*.rs and save_join_runs/{absorb,saves}.rs reach it through the
//! binary.

use wuji_types::FolderKind;

use super::{attempt_status_next, read_status, status_next};
use crate::join::RequestRun;
use crate::shell::ShellContext;

/// What status would give as next for `run`'s folder (attempt_status_next in an attempt folder, status_next
/// otherwise), read for `verb`; "ccwuji status" when it cannot be read.
pub fn next_as_status(context: &ShellContext, run: &RequestRun, verb: &str) -> String {
    match (read_status(run.folder, &run.settings, &context.actor, verb), run.folder.record.kind) {
        (Ok(state), FolderKind::Attempt(_)) => attempt_status_next(&state),
        (Ok(state), FolderKind::Request | FolderKind::Zone) => status_next(&state),
        (Err(_), _) => "ccwuji status".to_string(),
    }
}
