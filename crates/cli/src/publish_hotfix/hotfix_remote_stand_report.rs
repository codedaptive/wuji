//! hotfix_remote_stand_report: the answer of land's publish_hotfix_recorded with a remote that stands away from the
//! local origin branch turned into publish-hotfix's report, exit 3, nothing pushed or moved (SPEC-cli 06, the
//! publish-hotfix row: RemoteBehind and RemoteDiverged as publish's).

use gitio::Oid;
use land::{CheckedPublish, HotfixJudged, HotfixOutcome, LandRefs};

use crate::landing::remote_stand_refusal;
use crate::report::Report;

const VERB: &str = "publish-hotfix";
const STILL: &str = "nothing was pushed or moved";

/// Checked is handed back as Ok for the caller to report. RemoteBehind and RemoteDiverged are Err of
/// remote_stand_refusal's exit 3 report as "publish-hotfix", its second line that nothing was pushed or moved:
/// RemoteBehind ("remote-behind", the remote's origin branch at `found` or absent, behind the local one at `expected`)
/// next publishes `hotfix` again with --catch-up; RemoteDiverged ("remote-diverged") next decides which line stands,
/// then publishes `hotfix` again.
pub(crate) fn hotfix_remote_stand_report(
    judged: HotfixJudged,
    refs: &LandRefs,
    hotfix: &Oid,
) -> Result<CheckedPublish<HotfixOutcome>, Report> {
    match judged {
        HotfixJudged::Checked(checked) => Ok(checked),
        HotfixJudged::RemoteBehind { found, expected } => Err(remote_stand_refusal(
            VERB,
            refs,
            found.as_ref(),
            &expected,
            false,
            STILL,
            &format!(
                "ccwuji publish-hotfix {hotfix} --catch-up --actor <name>, to push the unpushed commits with the fix, \
                 once they are meant for the remote"
            ),
        )),
        HotfixJudged::RemoteDiverged { found, expected } => Err(remote_stand_refusal(
            VERB,
            refs,
            Some(&found),
            &expected,
            true,
            STILL,
            &format!(
                "decide which line stands (Wuji moves origin only forward), then ccwuji publish-hotfix {hotfix} \
                 --actor <name>"
            ),
        )),
    }
}
