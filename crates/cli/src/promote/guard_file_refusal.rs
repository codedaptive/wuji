use std::path::Path;

use wuji_types::GuardError;

use super::VERB;
use verbs::report::{ExitCode, Report};

pub(super) fn guard_file_refusal(common: &Path, bad: Option<&GuardError>) -> Report {
    let (outcome, line, next) = match bad {
        None => (
            "no-guard-config",
            format!(
                "there is no guard.json under {}, so no branch is protected and nothing moved",
                common.join("wuji").display()
            ),
            "ccwuji guard install --actor <name>",
        ),
        Some(error) => (
            "bad-config",
            format!("{error}; nothing moved"),
            "mend or remove guard.json by hand, then ccwuji guard install --actor <name>",
        ),
    };
    Report {
        verb: VERB.into(),
        exit: ExitCode::Usage,
        outcome: outcome.into(),
        lines: vec![line],
        owner: Some("the harness that installs the guard".into()),
        next: next.into(),
        fields: vec![],
    }
}
