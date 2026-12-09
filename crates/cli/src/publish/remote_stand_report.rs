//! remote_stand_report: the answer of land's publish_with_push_judged with a remote that stands away from the local
//! origin branch turned into publish's report, exit 3, nothing pushed or moved (SPEC-cli 06, the publish row).

use land::{CheckedPublish, LandRefs, PublishJudged, PublishOutcome};

use crate::report::{ExitCode, OutValue, Report};

const OWNER: &str = "whoever publishes this repository";
const STILL: &str = "nothing was pushed or moved; the landing is still in flight";

/// Checked is handed back as Ok for the caller to report. RemoteBehind is Err of exit 3 "remote-behind": the remote's
/// origin branch at `found` (or absent) is behind the local one at `expected`, which holds commits never pushed; next
/// publishes again with --catch-up. RemoteDiverged is Err of exit 3 "remote-diverged": the two have moved apart; next
/// decides which line stands, then publishes again. Both are owned by whoever publishes the repository, with fields
/// found (null when absent), expected and pushed (false).
pub fn remote_stand_report(
    judged: PublishJudged,
    refs: &LandRefs,
) -> Result<CheckedPublish<PublishOutcome>, Report> {
    let remote = &refs.remote;
    let branch = &refs.origin_branch;
    let (outcome, line, next, found, expected) = match judged {
        PublishJudged::Checked(checked) => return Ok(checked),
        PublishJudged::RemoteBehind { found, expected } => (
            "remote-behind",
            match &found {
                Some(found) => format!(
                    "{remote}'s {branch} at {found} is behind the local {branch} at {expected}, which holds commits \
                     never pushed"
                ),
                None => {
                    format!("{remote} has no {branch}; the local {branch} at {expected} holds commits never pushed")
                }
            },
            "ccwuji publish --catch-up --actor <name>, to push them with this batch, once they are meant for the \
             remote",
            found,
            expected,
        ),
        PublishJudged::RemoteDiverged { found, expected } => (
            "remote-diverged",
            format!("{remote}'s {branch} at {found} and the local {branch} at {expected} have each moved apart"),
            "decide which line stands (Wuji moves origin only forward), then ccwuji publish --actor <name>",
            Some(found),
            expected,
        ),
    };
    Err(Report {
        verb: "publish".to_string(),
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: vec![line, STILL.to_string()],
        owner: Some(OWNER.to_string()),
        next: next.to_string(),
        fields: vec![
            ("found".to_string(), found.map_or(OutValue::Null, |found| OutValue::Text(found.to_string()))),
            ("expected".to_string(), OutValue::Text(expected.to_string())),
            ("pushed".to_string(), OutValue::Bool(false)),
        ],
    })
}
