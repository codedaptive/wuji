// codechi:test rit
//! hotfix_remote_stand_report: a behind and a diverged remote each refused as publish-hotfix with its outcome, the
//! hotfix's own second line and next step; a Checked answer handed back as it is. The refusal's first line, owner
//! and fields are remote_stand_refusal's, proven in landing's remote_stand_refusal_tests.

use land::{CheckedPublish, HotfixJudged, HotfixRefusal, LandRefs};
use wuji_types::{Oid, PushRefusal};

use super::hotfix_remote_stand_report;
use crate::report::{ExitCode, OutValue};

const FOUND: &str = "1111111111111111111111111111111111111111";
const EXPECTED: &str = "2222222222222222222222222222222222222222";
const HOTFIX: &str = "3333333333333333333333333333333333333333";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

#[test]
fn hotfix_remote_stand_report_refuses_a_behind_or_diverged_remote_or_a_refused_push() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    };
    let rows = [
        (
            "remote-behind",
            HotfixJudged::RemoteBehind { found: Some(oid(FOUND)), expected: oid(EXPECTED) },
            "ccwuji publish-hotfix 3333333333333333333333333333333333333333 --catch-up --actor <name>, to push the \
             unpushed commits with the fix, once they are meant for the remote",
        ),
        (
            "remote-diverged",
            HotfixJudged::RemoteDiverged { found: oid(FOUND), expected: oid(EXPECTED) },
            "decide which line stands (Wuji moves origin only forward), then ccwuji publish-hotfix \
             3333333333333333333333333333333333333333 --actor <name>",
        ),
    ];
    for (outcome, judged, next) in rows {
        let report = hotfix_remote_stand_report(judged, &refs, &oid(HOTFIX)).unwrap_err();
        assert_eq!(
            (report.verb.as_str(), report.outcome.as_str(), report.lines[1].as_str(), report.next.as_str()),
            ("publish-hotfix", outcome, "nothing was pushed or moved", next),
        );
    }
    let refused = [
        (HotfixRefusal::Push(PushRefusal::Hook), "a hook on the remote declined it"),
        (HotfixRefusal::Guard("the origin's rule lacks review".to_string()), "the origin's rule lacks review"),
    ];
    for (refusal, words) in refused {
        let judged = HotfixJudged::PushRefused { refname: "refs/heads/main".to_string(), refusal };
        let report = hotfix_remote_stand_report(judged, &refs, &oid(HOTFIX)).unwrap_err();
        assert_eq!(
            (
                report.verb.as_str(),
                report.exit,
                report.outcome.as_str(),
                report.lines.clone(),
                report.next.as_str(),
                report.fields,
            ),
            (
                "publish-hotfix",
                ExitCode::Refused,
                "push-refused",
                vec![format!("origin refused refs/heads/main: {words}")],
                "clear what the remote refused, then ccwuji publish-hotfix 3333333333333333333333333333333333333333 \
                 --actor <name>",
                vec![
                    ("refname".to_string(), OutValue::Text("refs/heads/main".to_string())),
                    ("refusal".to_string(), OutValue::Text(words.to_string())),
                    ("pushed".to_string(), OutValue::Bool(false)),
                ],
            ),
        );
    }
    assert_eq!(
        hotfix_remote_stand_report(HotfixJudged::Checked(CheckedPublish::NoRule), &refs, &oid(HOTFIX)),
        Ok(CheckedPublish::NoRule)
    );
}
