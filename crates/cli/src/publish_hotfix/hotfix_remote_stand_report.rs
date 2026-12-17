use gitio::Oid;
use land::{CheckedPublish, HotfixJudged, HotfixOutcome, LandRefs};

use super::hotfix_push_refused_report;
use crate::landing::remote_stand_refusal;
use crate::report::Report;

const VERB: &str = "publish-hotfix";
const STILL: &str = "nothing was pushed or moved";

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
        HotfixJudged::PushRefused { refname, refusal } => {
            Err(hotfix_push_refused_report(refs, &refname, &refusal, hotfix))
        }
    }
}
