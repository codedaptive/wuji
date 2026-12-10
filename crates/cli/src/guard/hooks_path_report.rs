//! The report of an `ccwuji guard install` that land's check_hooks_path stopped, in the cli's own words: land's and
//! gitio's Display texts are never printed.
//! hooks_path_report_tests checks both arms against hand-written reports.

use land::HooksPathError;

use crate::report::{failure_report, next_word, ExitCode, Report};

const VERB: &str = "guard";

/// - Relative { value }: exit 3 Refused, outcome "refused", lines "core.hooksPath is \"<value>\", not an absolute
///   path: ..." (git resolves a relative hooks path in each folder, so one install cannot guard them all) and
///   "nothing was written", owner "the repository's git config", next setting core.hooksPath to an absolute folder,
///   then `ccwuji guard install --actor <name> --chain <value>`, so the hooks in the relative folder run as the
///   chain; the value goes in through report::next_word (one shell word in plain, raw in --json). Fields: none.
/// - Git: failure_report, "git could not read core.hooksPath".
pub fn hooks_path_report(error: &HooksPathError) -> Report {
    match error {
        HooksPathError::Relative { value } => Report {
            verb: VERB.to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![
                format!(
                    "core.hooksPath is \"{}\", not an absolute path: git resolves a relative hooks path in each \
                     folder, so one install cannot guard them all",
                    value.display()
                ),
                "nothing was written".to_string(),
            ],
            owner: Some("the repository's git config".to_string()),
            next: format!(
                "set core.hooksPath to an absolute folder, then ccwuji guard install --actor <name> --chain {}",
                next_word(&value.display().to_string())
            ),
            fields: Vec::new(),
        },
        HooksPathError::Git(_) => failure_report(VERB, "git could not read core.hooksPath"),
    }
}
