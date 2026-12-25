// codechi:test rit
//! publish_recorded_error_report: a push not recorded, pushed or refused, is a failure naming which, next a plain
//! publish; a Publish error is publish_error_report's report.

use wuji_types::{LandRefs, PublishError, PublishRecordedError};

use super::publish_recorded_error_report;
use verbs::report::{ExitCode, Report};

#[test]
fn publish_recorded_error_report_words_each_answer() {
    let refs = LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integ".to_string(),
        remote: "upstream".to_string(),
    };
    let failed = |line: &str| Report {
        verb: "publish".to_string(),
        exit: ExitCode::Failure,
        outcome: "failed".to_string(),
        lines: vec![line.to_string()],
        owner: None,
        next: "ccwuji publish --actor <name>".to_string(),
        fields: Vec::new(),
    };
    let rows = [
        (
            "pushed",
            PublishRecordedError::PushNotRecorded { op_id: "op-7".to_string(), pushed: true },
            failed("the push ran (pushed) but the op log did not record it"),
        ),
        (
            "refused",
            PublishRecordedError::PushNotRecorded { op_id: "op-7".to_string(), pushed: false },
            failed("the push ran (refused) but the op log did not record it"),
        ),
        (
            "publish error",
            PublishRecordedError::Publish(PublishError::RemoteMissing {
                remote: "upstream".to_string(),
                refname: "refs/heads/main".to_string(),
            }),
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["upstream has no refs/heads/main to publish onto; nothing was pushed".to_string()],
                owner: Some("the remote upstream".to_string()),
                next: "create refs/heads/main on upstream, then ccwuji publish --actor <name>".to_string(),
                fields: Vec::new(),
            },
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(publish_recorded_error_report(&error, &refs), expected, "{name}");
    }
}
