// codechi:test rit

use wuji_types::{LandRefs, Oid, PublishAnswer, PublishJudged};

use super::remote_stand_report;

const FOUND: &str = "1111111111111111111111111111111111111111";
const EXPECTED: &str = "2222222222222222222222222222222222222222";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

#[test]
fn remote_stand_report_refuses_a_behind_or_diverged_remote() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    };
    let rows = [
        (
            "behind",
            PublishJudged::RemoteBehind { found: Some(oid(FOUND)), expected: oid(EXPECTED) },
            "ccwuji publish --catch-up --actor <name>, to push them with this batch, once they are meant for the \
             remote",
        ),
        (
            "diverged",
            PublishJudged::RemoteDiverged { found: oid(FOUND), expected: oid(EXPECTED) },
            "decide which line stands (Wuji moves origin only forward), then ccwuji publish --actor <name>",
        ),
    ];
    for (name, judged, next) in rows {
        let Err(report) = remote_stand_report(judged, &refs) else { panic!("{name}: not refused") };
        assert_eq!(report.verb, "publish", "{name}");
        assert_eq!(report.lines[1], "nothing was pushed or moved; the landing is still in flight", "{name}");
        assert_eq!(report.next, next, "{name}");
    }
    for (judged, answer, pushed) in [
        (
            PublishJudged::Published { origin: oid(EXPECTED), pushed: true },
            PublishAnswer::Published { origin: oid(EXPECTED) },
            true,
        ),
        (
            PublishJudged::Published { origin: oid(EXPECTED), pushed: false },
            PublishAnswer::Published { origin: oid(EXPECTED) },
            false,
        ),
        (PublishJudged::OriginMoved { found: oid(FOUND) }, PublishAnswer::OriginMoved { found: oid(FOUND) }, false),
        (PublishJudged::NothingToPublish, PublishAnswer::NothingToPublish, false),
    ] {
        assert_eq!(remote_stand_report(judged, &refs), Ok((answer, pushed)));
    }
}
