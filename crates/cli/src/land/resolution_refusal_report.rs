//! resolution_refusal_report: the report of a `ccwuji land <commit> --resolution <commit>` that land refused before
//! writing anything, because the landing takes no resolution or the resolution reaches outside its conflicts.

use std::path::PathBuf;

use ::land::Squash;
use wuji_types::Oid;

use crate::report::{ExitCode, OutValue, Report};

const VERB: &str = "land";

/// `outside` is None for land's NotConflicted (the landing is a fast-forward or a clean merge) and the paths of its
/// OutsideConflicts (where the resolution's tree differs from the landing merge's outside the conflicted files);
/// land's Batch answers are not this report's. Both are exit 3 and say nothing was landed. NotConflicted: outcome
/// "not-conflicted", no owner, next lands the commit without a resolution. OutsideConflicts: outcome
/// "outside-conflicts", the paths joined by ", " in the line, owner "whoever made the resolution", next remakes the
/// resolution from the landing merge, then lands again with it. Fields change_id, commit, resolution, and paths for
/// OutsideConflicts.
pub fn resolution_refusal_report(squash: &Squash, resolution: &Oid, outside: Option<&[PathBuf]>) -> Report {
    let commit = &squash.commit;
    let mut fields = vec![
        text("change_id", squash.change_id.to_string()),
        text("commit", commit.to_string()),
        text("resolution", resolution.to_string()),
    ];
    let (outcome, line, owner, next) = match outside {
        None => (
            "not-conflicted",
            format!("{commit} lands without a conflict, so it takes no resolution; nothing was landed"),
            None,
            format!("ccwuji land {commit} --actor <name>"),
        ),
        Some(paths) => {
            let paths: Vec<String> = paths.iter().map(|path| path.display().to_string()).collect();
            let line = format!(
                "the resolution {resolution} differs from the landing merge outside its conflicted files, at {}; \
                 nothing was landed",
                paths.join(", ")
            );
            fields.push(("paths".to_string(), OutValue::Texts(paths)));
            let next = format!(
                "make the resolution from the landing merge, changing only its conflicted files, then ccwuji land \
                 {commit} --resolution <commit> --actor <name>"
            );
            ("outside-conflicts", line, Some("whoever made the resolution".to_string()), next)
        }
    };
    Report {
        verb: VERB.to_string(),
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: vec![line],
        owner,
        next,
        fields,
    }
}

fn text(name: &str, value: String) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value))
}
