//! remote_stand_report: a remote behind (at a commit, and absent) and a diverged remote, each with its exit, outcome,
//! lines, owner, next and fields; a Checked answer handed back as it is.

use gitio::Oid;
use land::{CheckedPublish, LandRefs, PublishJudged};

use super::remote_stand_report;
use crate::report::{ExitCode, OutValue, Report};

const FOUND: &str = "1111111111111111111111111111111111111111";
const EXPECTED: &str = "2222222222222222222222222222222222222222";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn refused(outcome: &str, first: &str, next: &str, found: OutValue) -> Report {
    Report {
        verb: "publish".to_string(),
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: vec![first.to_string(), "nothing was pushed or moved; the landing is still in flight".to_string()],
        owner: Some("whoever publishes this repository".to_string()),
        next: next.to_string(),
        fields: vec![
            ("found".to_string(), found),
            ("expected".to_string(), OutValue::Text(EXPECTED.to_string())),
            ("pushed".to_string(), OutValue::Bool(false)),
        ],
    }
}

#[test]
fn remote_stand_report_refuses_a_behind_or_diverged_remote() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    };
    let catch_up = "ccwuji publish --catch-up --actor <name>, to push them with this batch, once they are meant for \
                    the remote";
    let rows = [
        (
            "behind",
            PublishJudged::RemoteBehind { found: Some(oid(FOUND)), expected: oid(EXPECTED) },
            Err(refused(
                "remote-behind",
                "origin's main at 1111111111111111111111111111111111111111 is behind the local main at \
                 2222222222222222222222222222222222222222, which holds commits never pushed",
                catch_up,
                OutValue::Text(FOUND.to_string()),
            )),
        ),
        (
            "behind, absent",
            PublishJudged::RemoteBehind { found: None, expected: oid(EXPECTED) },
            Err(refused(
                "remote-behind",
                "origin has no main; the local main at 2222222222222222222222222222222222222222 holds commits never \
                 pushed",
                catch_up,
                OutValue::Null,
            )),
        ),
        (
            "diverged",
            PublishJudged::RemoteDiverged { found: oid(FOUND), expected: oid(EXPECTED) },
            Err(refused(
                "remote-diverged",
                "origin's main at 1111111111111111111111111111111111111111 and the local main at \
                 2222222222222222222222222222222222222222 have each moved apart",
                "decide which line stands (Wuji moves origin only forward), then ccwuji publish --actor <name>",
                OutValue::Text(FOUND.to_string()),
            )),
        ),
        ("checked", PublishJudged::Checked(CheckedPublish::NoRule), Ok(CheckedPublish::NoRule)),
    ];
    for (name, judged, expected) in rows {
        assert_eq!(remote_stand_report(judged, &refs), expected, "{name}");
    }
}
