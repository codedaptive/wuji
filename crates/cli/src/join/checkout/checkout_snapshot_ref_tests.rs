// codechi:test zut
use verbs::report::{ExitCode, Report};
use wuji_types::{GitError, SnapshotTarget};

use super::checkout_snapshot_ref;

#[test]
fn a_checkouts_snapshot_ref_is_named_or_refused_under_the_verb() {
    for (branch, expected) in [
        ("refs/heads/topic/a", Ok("refs/wuji/checkout-snap/topic/a")),
        ("refs/heads/bad..name", Err("refs/wuji/checkout-snap/bad..name is not a valid ref name")),
        ("refs/tags/v1", Err("the snapshot ref cannot be named: branch \"refs/tags/v1\" is not under refs/heads/")),
        ("refs/heads/unread", Err("git: no exit code: ref format check failed")),
    ] {
        let target = SnapshotTarget::Checkout { branch: branch.to_string(), actor: "ops".to_string() };
        let answer = checkout_snapshot_ref(&target, "undo", |name| match name {
            "refs/wuji/checkout-snap/topic/a" => Ok(true),
            "refs/wuji/checkout-snap/bad..name" => Ok(false),
            _ => Err(GitError::refusal(vec![], "ref format check failed")),
        });
        let expected = expected.map(str::to_string).map_err(|line: &str| Report {
            verb: "undo".to_string(),
            exit: ExitCode::Failure,
            outcome: "failed".to_string(),
            lines: vec![line.to_string()],
            owner: None,
            next: "repeat the same command".to_string(),
            fields: vec![],
        });
        assert_eq!(answer, expected, "{branch}");
    }
}
