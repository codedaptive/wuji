//! The refusal of `ccwuji commit-files` in a zone folder where a stopped run left its paths staged and zone/<zone> has
//! moved since. stopped_run_refusal_tests covers it.

use std::path::{Path, PathBuf};

use wuji_types::Oid;

use verbs::report::{next_word, ExitCode, OutValue, Report};

/// Exit 3 "refused", owner "zone <zone>", fields zone and tip: a line naming the commit the paths were staged on
/// and the tip the branch has moved to, then that nothing was written. Next puts the paths back in the index as
/// `staged_on` has them, then refreshes the folder, then runs ccwuji commit-files again. The refresh brings the folder
/// onto the tip unless the tip's move changed a path the folder has an edit in (a named path, whose stopped-run
/// content is then such an edit, or an unnamed edit): git refuses it and nothing is lost. So next says to move that
/// file aside and put it back after. In the next each path and the folder go in as a fill-in word (report::next_word),
/// so the printed next shows each as one shell word and --json shows it raw.
pub fn stopped_run_refusal(zone: &str, folder: &Path, staged_on: &Oid, tip: &Oid, paths: &[PathBuf]) -> Report {
    let words: Vec<String> = paths.iter().map(|path| next_word(&path.display().to_string())).collect();
    Report {
        verb: "commit-files".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![
            format!(
                "a stopped ccwuji commit-files left the named paths staged on {staged_on}; zone/{zone} has moved to {tip} \
                 since"
            ),
            "nothing was written and no ref moved".to_string(),
        ],
        owner: Some(format!("zone {zone}")),
        next: format!(
            "git restore --staged --source={staged_on} -- {}, then ccwuji folder refresh {} --actor <name> (if the \
             refresh refuses on a path, move that file aside and put it back after), then ccwuji commit-files again",
            words.join(" "),
            next_word(&folder.display().to_string())
        ),
        fields: vec![
            ("zone".to_string(), OutValue::Text(zone.to_string())),
            ("tip".to_string(), OutValue::Text(tip.to_string())),
        ],
    }
}
