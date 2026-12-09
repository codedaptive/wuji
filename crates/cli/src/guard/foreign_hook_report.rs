//! The refusal of an `ccwuji guard` that found hooks Wuji did not write, in the cli's own words; guard_state_report
//! and guard_error_report each build on it, so status and install refuse a foreign hook alike, and chain_report takes
//! its owner and next for a chain that is the hooks folder.

use std::path::PathBuf;

use crate::report::{ExitCode, Report};

/// Exit 3 Refused, outcome "foreign-hook". Lines: one per path in `foreign`, "<path> is a hook Wuji did not
/// write; Wuji never overwrites one". Owner: "the repository's own hooks". Next: move the repository's own hooks to
/// their own folder, then `ccwuji guard install --actor <name> --chain <that folder>`, so Wuji's hooks run them.
/// Fields: none.
pub fn foreign_hook_report(foreign: &[PathBuf]) -> Report {
    Report {
        verb: "guard".to_string(),
        exit: ExitCode::Refused,
        outcome: "foreign-hook".to_string(),
        lines: foreign
            .iter()
            .map(|path| format!("{} is a hook Wuji did not write; Wuji never overwrites one", path.display()))
            .collect(),
        owner: Some("the repository's own hooks".to_string()),
        next: "move the repository's own hooks to their own folder, then ccwuji guard install --actor <name> --chain \
               <that folder>"
            .to_string(),
        fields: Vec::new(),
    }
}
