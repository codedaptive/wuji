//! remote_stand_report: the answer of land's publish_with_push_judged_recorded with a remote that stands away from
//! the local origin branch turned into publish's report, exit 3, nothing pushed or moved (SPEC-cli 06, the publish
//! row).

use wuji_types::{CheckedPublish, LandRefs, PublishJudged, PublishOutcome};

use crate::landing::remote_stand_refusal;
use verbs::report::Report;

const VERB: &str = "publish";
const STILL: &str = "nothing was pushed or moved; the landing is still in flight";
const CATCH_UP: &str =
    "ccwuji publish --catch-up --actor <name>, to push them with this batch, once they are meant for the remote";
const DECIDE: &str = "decide which line stands (Wuji moves origin only forward), then ccwuji publish --actor <name>";

/// Checked is handed back as Ok for the caller to report. RemoteBehind and RemoteDiverged are Err of
/// remote_stand_refusal's exit 3 report as "publish", its second line that nothing was pushed or moved and the landing
/// is still in flight: RemoteBehind ("remote-behind", the remote's origin branch at `found` or absent, behind the
/// local one at `expected`) next publishes again with --catch-up; RemoteDiverged ("remote-diverged") next decides
/// which line stands, then publishes again.
pub fn remote_stand_report(
    judged: PublishJudged,
    refs: &LandRefs,
) -> Result<CheckedPublish<PublishOutcome>, Report> {
    match judged {
        PublishJudged::Checked(checked) => Ok(checked),
        PublishJudged::RemoteBehind { found, expected } => {
            Err(remote_stand_refusal(VERB, refs, found.as_ref(), &expected, false, STILL, CATCH_UP))
        }
        PublishJudged::RemoteDiverged { found, expected } => {
            Err(remote_stand_refusal(VERB, refs, Some(&found), &expected, true, STILL, DECIDE))
        }
    }
}
