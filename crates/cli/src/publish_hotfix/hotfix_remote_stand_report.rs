//! hotfix_remote_stand_report: the answer of land's publish_hotfix_recorded with a remote that stands away from the
//! local origin branch turned into publish-hotfix's report, exit 3, nothing pushed or moved (SPEC-cli 06, the
//! publish-hotfix row: RemoteBehind and RemoteDiverged as publish's).

use gitio::Oid;
use land::{CheckedPublish, HotfixJudged, HotfixOutcome, HotfixRefusal, LandRefs};

use crate::landing::{landing_refusal, push_refusal_words, remote_stand_refusal};
use crate::report::{OutValue, Report};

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
            let refusal = match refusal {
                HotfixRefusal::Push(refusal) => push_refusal_words(&refusal),
                HotfixRefusal::Guard(text) => text,
            };
            let mut report = landing_refusal(
                VERB,
                vec![format!("{} refused {refname}: {refusal}", refs.remote)],
                &format!("the remote {}", refs.remote),
                format!("clear what the remote refused, then ccwuji publish-hotfix {hotfix} --actor <name>"),
            );
            report.outcome = "push-refused".to_string();
            report.fields = vec![
                ("refname".to_string(), OutValue::Text(refname)),
                ("refusal".to_string(), OutValue::Text(refusal)),
                ("pushed".to_string(), OutValue::Bool(false)),
            ];
            Err(report)
        }
    }
}
