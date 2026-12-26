// codechi:test zut
use std::io::Error;

use verbs::report::ExitCode;
use wuji_types::{JoinError, JoinRunError, Oid, OplogError};

use super::checkout_join_refusal_report;

const MOVED: &str = "refs/heads/work-a moved as the work was saved first";

#[test]
fn each_checkout_refusal_names_the_checkout_its_branch_and_its_parent() {
    let commit = Oid::parse(&"2".repeat(40)).unwrap();
    let rows = [
        (
            JoinRunError::ZoneMissing("refs/heads/main".into()),
            ExitCode::Refused,
            "main does not exist",
            None,
            "repeat once the parent branch exists",
        ),
        (
            JoinRunError::RequestMissing("refs/heads/work-a".into()),
            ExitCode::Refused,
            "work-a does not exist; nothing to join",
            Some("this checkout"),
            "make the checkout again, then ccwuji join",
        ),
        (
            JoinRunError::Unrelated { zone_ref: "refs/heads/main".into(), request_ref: "refs/heads/work-a".into() },
            ExitCode::Refused,
            "work-a shares no history with main; join refuses and moved no ref",
            Some("this checkout"),
            "cut the checkout again from main",
        ),
        (
            JoinRunError::Replay(JoinError::MergeCommit(commit.clone())),
            ExitCode::Refused,
            "join replay: commit 2222222222222222222222222222222222222222 is a merge commit; replay takes one-parent \
             commits only; join moved no ref",
            Some("this checkout"),
            "rewrite the checkout's commits as one-parent commits with author dates, then ccwuji join",
        ),
        (
            JoinRunError::StateRemove { path: "/r/wuji-join.json".into(), source: Error::other("denied") },
            ExitCode::Failure,
            "/r/wuji-join.json: denied; work-a was moved but the join state was not removed; check that folder and \
             its permissions, then run `ccwuji resolve` again to finish",
            None,
            "repeat the same command",
        ),
    ];
    for (error, exit, line, owner, next) in rows {
        let report = checkout_join_refusal_report("join", &error, "work-a", "main", Some(MOVED), None);
        assert_eq!(report.exit, exit, "{error:?}");
        assert_eq!(report.lines, [MOVED, line], "{error:?}");
        assert_eq!(report.owner.as_deref(), owner, "{error:?}");
        assert_eq!(report.next, next, "{error:?}");
    }
}

#[test]
fn a_parent_moved_by_someone_else_is_read_from_the_log_by_the_checkout() {
    let error = JoinRunError::Oplog(OplogError::Protected {
        refname: "refs/heads/main".into(),
        current: None,
        new: Oid::parse(&"2".repeat(40)).unwrap(),
        by: "join".into(),
    });
    let report = checkout_join_refusal_report("join", &error, "work-a", "main", None, None);
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.owner.as_deref(), Some("whoever moved refs/heads/main"));
    assert_eq!(report.next, "read what moved it with ccwuji log --ref refs/heads/main, then ccwuji join");
}
