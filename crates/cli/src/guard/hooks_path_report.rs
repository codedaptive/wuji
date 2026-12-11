//! The report of an `ccwuji guard install` that land's check_hooks_path stopped, in the cli's own words: land's and
//! gitio's Display texts are never printed. shared_status_report builds `ccwuji guard status`'s shared answer from
//! the Shared arm, and guard_state_report adds the Relative arm's lines and the Shared arm's fields to its answers.
//! hooks_path_report_tests checks every arm against hand-written reports.

use std::path::Path;

use gitio::ConfigScope;
use land::HooksPathError;

use super::scope_word;
use crate::report::{failure_report, next_word, ExitCode, OutValue, Report};

const VERB: &str = "guard";

/// - Relative { value }: exit 3 Refused, outcome "refused", lines "core.hooksPath is \"<value>\", not an absolute
///   path: ..." (git resolves a relative hooks path in each folder, so one install cannot guard them all) and
///   "nothing was written", owner "the repository's git config", next setting core.hooksPath to an absolute folder,
///   then `ccwuji guard install --actor <name> --chain <value>`, so the hooks in the relative folder run as the
///   chain; the value goes in through report::next_word (one shell word in plain, raw in --json). Fields: none.
/// - Shared { value, scope, origin, folder }: exit 3 Refused, outcome "shared-hooks-folder": shared_report.
/// - Git: failure_report, "git could not read core.hooksPath".
pub fn hooks_path_report(error: &HooksPathError, common: &Path) -> Report {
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
        HooksPathError::Shared { value, scope, origin, folder } => {
            shared_report(value, *scope, origin, folder, &common.join("hooks"))
        }
        HooksPathError::Git(_) => failure_report(VERB, "git could not read core.hooksPath"),
    }
}

/// Five lines an agent can pass to its user as they stand: the value, the scope (git's word) and the file that sets
/// it, with the folder every repository using that config shares; why the guard's hooks there would break the
/// repositories without Wuji; "nothing was written"; how to guard this repository alone; where to read more. Owner
/// "the <scope> git config (<origin>)". Next: set core.hooksPath to `own_folder` (the common dir's hooks), which
/// `git config` writes to the repository's own config, then install with `--chain <folder>` so the shared folder's
/// hooks still run here; both paths through report::next_word. Fields: hooks_path, scope, origin, folder,
/// own_folder.
fn shared_report(value: &Path, scope: ConfigScope, origin: &Path, folder: &Path, own_folder: &Path) -> Report {
    let scope = scope_word(scope);
    let [value, origin, folder, own_folder] = [value, origin, folder, own_folder].map(|path| path.display().to_string());
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: "shared-hooks-folder".to_string(),
        lines: vec![
            format!(
                "core.hooksPath is \"{value}\", set in the {scope} git config ({origin}): every repository that uses \
                 that config shares the hooks folder {folder}"
            ),
            "the guard's hooks there would run in each of those repositories, and in each one where Wuji is not set \
             up git would refuse every ref update, every commit and even git init"
                .to_string(),
            "nothing was written".to_string(),
            "to guard this repository alone, give it a hooks folder of its own; --chain <folder> keeps the shared \
             folder's hooks running here after the guard allows a move"
                .to_string(),
            "more: \"Using Wuji across many repositories\" in Wuji's README".to_string(),
        ],
        owner: Some(format!("the {scope} git config ({origin})")),
        next: format!(
            "git config core.hooksPath {}, then ccwuji guard install --actor <name> --chain {}",
            next_word(&own_folder),
            next_word(&folder)
        ),
        fields: vec![
            ("hooks_path".to_string(), OutValue::Text(value)),
            ("scope".to_string(), OutValue::Text(scope.to_string())),
            ("origin".to_string(), OutValue::Text(origin)),
            ("folder".to_string(), OutValue::Text(folder)),
            ("own_folder".to_string(), OutValue::Text(own_folder)),
        ],
    }
}
