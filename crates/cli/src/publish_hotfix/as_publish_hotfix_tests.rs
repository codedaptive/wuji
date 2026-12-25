// codechi:test rit
//! as_publish_hotfix: publish's reports told as publish-hotfix's, the repeat in their next naming the hotfix with the
//! same push setting (SPEC-cli 06; an open hotfix push intent under --no-push, next `ccwuji publish-hotfix <commit>`).

use wuji_types::{LandRefs, Oid, OpPhase, PublishError};

use super::as_publish_hotfix;
use crate::landing::publish_error_report;
use verbs::report::{ExitCode, Report};

const HOTFIX: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn with_next(next: &str) -> Report {
    Report {
        verb: "publish".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec!["a line".to_string()],
        owner: Some("an owner".to_string()),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn as_publish_hotfix_cases() {
    let intent = |phase| publish_error_report(&PublishError::PushIntent { op_id: "op-3".to_string(), phase }, &refs());
    let rows: Vec<(&str, Report, String)> = vec![
        (
            "an open hotfix push intent under --no-push",
            intent(OpPhase::Intent),
            format!("ccwuji publish-hotfix {HOTFIX} --actor <name>: a plain publish reads the remote and closes the intent"),
        ),
        (
            "a push intent already done",
            intent(OpPhase::Done),
            format!("check origin's main, then ccwuji publish-hotfix {HOTFIX} --actor <name>"),
        ),
        (
            "the --no-push repeat keeps --no-push",
            with_next("record it, then ccwuji publish --no-push --actor <name>"),
            format!("record it, then ccwuji publish-hotfix {HOTFIX} --no-push --actor <name>"),
        ),
        (
            "a checked-out branch keeps its next",
            publish_error_report(
                &PublishError::CheckedOut { branch: "main".to_string(), paths: vec!["/work/main".into()] },
                &refs(),
            ),
            "git -C /work/main switch --detach, then repeat the same command".to_string(),
        ),
        ("a next with no repeat", with_next("nothing to do"), "nothing to do".to_string()),
    ];
    for (name, given, next) in rows {
        let expected = Report { verb: "publish-hotfix".to_string(), next, ..given.clone() };
        assert_eq!(as_publish_hotfix(given, &Oid::parse(HOTFIX).unwrap()), expected, "{name}");
    }
}
