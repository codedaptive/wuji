//! The report of a verb whose rename's move (SPEC-oplog "The rename's move") was refused: the folder step or the
//! refs step returned a RenameError.
//! Unit tests: shell/rename_error_report_tests. The ZIT crates/cli/tests/rename_runs covers BothFolders end to end.

use wuji_types::{OplogError, RenameError};

use crate::lock::scoped_lock_report;
use crate::report::{failure_report, next_word, ExitCode, OutValue, Report};

/// - BothFolders: exit 3 Refused, naming both folders, nothing changed; next: keep the one in use and move the
///   other out of the store by hand (SPEC-oplog, step 1). Fields: old_folder and new_folder.
/// - Lock, the rename's own lock not taken in the refs step (oplog::move_old_refs): scoped_lock_report, a lock held
///   by another run is busy, exit 4 (SPEC-cli 01), naming the holder, its line ending "the old refs were not moved"
///   rather than "nothing ran", since the folder step and the hook step before it may already have moved things.
/// - Oplog(Mixed): exit 3 Refused (SPEC-oplog, step 3: a repeat meets the same open op), naming the op as open
///   with its refs neither all moved nor all unmoved; next: ask the operator to settle it on its first ref, with
///   the log command that shows who moved that ref, the ref going into that command through report::next_word (one
///   shell word in plain, raw in --json) and staying raw in the prose. Worded for anyone: agent verbs run the move
///   too.
/// - FolderNotMoved, Io: failure_report (exit 5), naming what failed in the cli's own words (Io adds the disk's
///   error text).
/// - Oplog(Lock), the op log's own lock not taken in the refs step: scoped_lock_report, busy, exit 4, naming the
///   holder, its line ending "the old refs were not moved" rather than "nothing ran", since the folder step may
///   already have moved the store folder.
/// - Every other Oplog: failure_report (exit 5) with the RenameError's own text, so the op log's detail is kept.
pub(crate) fn rename_error_report(verb: &str, error: &RenameError) -> Report {
    match error {
        RenameError::BothFolders { old, new } => Report {
            verb: verb.to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                format!("both store folders are there: {} and {}", old.display(), new.display()),
                "nothing changed".to_string(),
            ],
            owner: Some("this repository's Wuji store".to_string()),
            next: "keep the one in use and move the other out of the store by hand".to_string(),
            fields: vec![
                ("old_folder".to_string(), OutValue::Text(old.display().to_string())),
                ("new_folder".to_string(), OutValue::Text(new.display().to_string())),
            ],
        },
        RenameError::Lock(e) => scoped_lock_report(verb, e, "the old refs were not moved"),
        RenameError::FolderNotMoved { old } => failure_report(
            verb,
            &format!(
                "the old store folder {} is not moved yet, so the old refs were not moved; nothing changed",
                old.display()
            ),
        ),
        RenameError::Io { path, source } => {
            failure_report(verb, &format!("moving {} to its new name failed: {source}", path.display()))
        }
        RenameError::Oplog(OplogError::Mixed { op_id, refs, .. }) => {
            // Mixed names at least one ref (some at new, some not), so `first` is never empty in practice.
            let first = refs.first().map_or("", |(one, _)| one.refname.as_str());
            Report {
                verb: verb.to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![format!("op {op_id} is open with its refs neither all moved nor all unmoved")],
                owner: None,
                next: format!(
                    "ask the operator to settle op {op_id} on {first} (ccwuji log --ref {} shows who moved it)",
                    next_word(first)
                ),
                fields: Vec::new(),
            }
        }
        RenameError::Oplog(OplogError::Lock(lock)) => scoped_lock_report(verb, lock, "the old refs were not moved"),
        RenameError::Oplog(_) => failure_report(verb, &error.to_string()),
    }
}
