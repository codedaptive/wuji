// codechi:test zut
use verbs::report::{ExitCode, Holder};
use wuji_types::{BranchPush, Oid};

use super::{push_answer_for, PushVerb};

type Row = (&'static str, BranchPush, (ExitCode, &'static str), Vec<&'static str>, [Option<&'static str>; 5]);

fn id() -> Oid {
    Oid::parse("1111111111111111111111111111111111111111").unwrap()
}

fn check(refname: &str, verb: PushVerb<'_>, rows: Vec<Row>) {
    let tip = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    for (name, input, (exit, outcome), lines, [owner, next, remote_commit, kept, reason]) in rows {
        let answer = push_answer_for(&input, "cloud", refname, &tip, verb);
        assert_eq!((answer.exit, answer.outcome.as_str()), (exit, outcome), "{name}");
        assert_eq!(answer.lines, lines, "{name}");
        assert_eq!(answer.owner.as_deref(), owner, "{name}");
        assert_eq!(answer.next.as_deref(), next, "{name}");
        assert_eq!(answer.remote_commit.as_ref().map(Oid::as_str), remote_commit, "{name}");
        assert_eq!(answer.kept.as_deref(), kept, "{name}");
        assert_eq!(answer.reason.as_deref(), reason, "{name}");
    }
}

#[test]
fn save_push_answers_follow_the_save_push_contract() {
    let rows = vec![
        (
            "pushed",
            BranchPush::Pushed { id: id(), kept: None },
            (ExitCode::Done, "pushed"),
            vec!["pushed refs/heads/req/cli/task to cloud; cloud holds 1111111111111111111111111111111111111111"],
            [None, None, Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "pushed-kept",
            BranchPush::Pushed { id: id(), kept: Some("refs/wuji/checkpoints/cli/task/old".into()) },
            (ExitCode::Done, "pushed"),
            vec![
                "kept cloud's earlier refs/heads/req/cli/task at refs/wuji/checkpoints/cli/task/old",
                "pushed refs/heads/req/cli/task to cloud; cloud holds 1111111111111111111111111111111111111111",
            ],
            [
                None,
                None,
                Some("1111111111111111111111111111111111111111"),
                Some("refs/wuji/checkpoints/cli/task/old"),
                None,
            ],
        ),
        (
            "already",
            BranchPush::AlreadyThere { id: id() },
            (ExitCode::Done, "already-pushed"),
            vec!["refs/heads/req/cli/task on cloud is already at 1111111111111111111111111111111111111111"],
            [None, None, Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "remote-ahead",
            BranchPush::RemoteAhead { remote_id: id() },
            (ExitCode::Failure, "push-failed"),
            vec![
                "the commit is saved here; cloud holds refs/heads/req/cli/task at 1111111111111111111111111111111111111111, which already contains 2222222222222222222222222222222222222222; nothing was pushed",
            ],
            [None, Some("ccwuji save-push"), Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "mismatch-id",
            BranchPush::NotVerified { remote_id: Some(id()) },
            (ExitCode::Failure, "check-mismatch"),
            vec![
                "pushed refs/heads/req/cli/task to cloud, but cloud holds 1111111111111111111111111111111111111111; the commit is saved here",
            ],
            [None, Some("ccwuji save-push"), Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "mismatch-empty",
            BranchPush::NotVerified { remote_id: None },
            (ExitCode::Failure, "check-mismatch"),
            vec!["pushed refs/heads/req/cli/task to cloud, but cloud holds nothing; the commit is saved here"],
            [None, Some("ccwuji save-push"), None, None, None],
        ),
        (
            "diverged",
            BranchPush::Diverged { remote_id: Some(id()), missing_here: false },
            (ExitCode::Refused, "remote-diverged"),
            vec![
                "the commit is saved here; cloud holds refs/heads/req/cli/task at 1111111111111111111111111111111111111111, which is not this request's last checkpoint and is not in this branch; nothing was pushed",
            ],
            [
                Some("whoever else pushed refs/heads/req/cli/task to cloud"),
                Some("ask whoever pushed refs/heads/req/cli/task to cloud, then ccwuji save-push"),
                Some("1111111111111111111111111111111111111111"),
                None,
                None,
            ],
        ),
        (
            "missing-here",
            BranchPush::Diverged { remote_id: Some(id()), missing_here: true },
            (ExitCode::Refused, "remote-diverged"),
            vec![
                "the commit is saved here; cloud holds refs/heads/req/cli/task at 1111111111111111111111111111111111111111, this request's last checkpoint, but that commit is no longer in this repository, so it cannot be kept; nothing was pushed",
            ],
            [
                Some("this request"),
                Some("ask the zone's coordinator; nothing on cloud was changed"),
                Some("1111111111111111111111111111111111111111"),
                None,
                None,
            ],
        ),
        (
            "deleted",
            BranchPush::Diverged { remote_id: None, missing_here: false },
            (ExitCode::Refused, "remote-diverged"),
            vec![
                "the commit is saved here; refs/heads/req/cli/task was deleted from cloud while this ran; nothing was pushed",
            ],
            [Some("whoever else pushed refs/heads/req/cli/task to cloud"), Some("ccwuji save-push"), None, None, None],
        ),
        (
            "remote-refused",
            BranchPush::RemoteRefused { why: "policy".into() },
            (ExitCode::Refused, "push-refused"),
            vec!["the commit is saved here; cloud refused refs/heads/req/cli/task: policy"],
            [
                Some("whoever runs cloud"),
                Some("fix what cloud refused, then ccwuji save-push"),
                None,
                None,
                Some("policy"),
            ],
        ),
        (
            "unreachable",
            BranchPush::Unreachable { reason: "fatal: offline\nsecond line\n".into() },
            (ExitCode::Failure, "remote-unreachable"),
            vec!["the commit is saved here; cloud could not be reached: fatal: offline"],
            [None, Some("ccwuji save-push"), None, None, Some("fatal: offline\nsecond line")],
        ),
        (
            "local-hook",
            BranchPush::LocalHookRefused { output: vec!["first".into(), "second".into()] },
            (ExitCode::Refused, "push-refused"),
            vec![
                "the commit is saved here; this repository's pre-push hook refused the push to cloud; nothing was pushed",
                "output: first",
                "output: second",
            ],
            [
                Some("whoever maintains the pre-push hook"),
                Some("fix what it reports, then ccwuji save-push"),
                None,
                None,
                Some("first\nsecond"),
            ],
        ),
        (
            "failed",
            BranchPush::Failed { reason: "log failed".into() },
            (ExitCode::Failure, "push-failed"),
            vec!["the commit is saved here; pushing refs/heads/req/cli/task to cloud failed: log failed"],
            [None, Some("ccwuji save-push"), None, None, Some("log failed")],
        ),
    ];
    check("refs/heads/req/cli/task", PushVerb::SavePush { holder: Holder::Request }, rows);
    let rows = vec![
        (
            "checkout-diverged",
            BranchPush::Diverged { remote_id: Some(id()), missing_here: false },
            (ExitCode::Refused, "remote-diverged"),
            vec!["the commit is saved here; cloud holds refs/heads/topic at 1111111111111111111111111111111111111111, which is not this checkout's last checkpoint and is not in this branch; nothing was pushed"],
            [
                Some("whoever else pushed refs/heads/topic to cloud"),
                Some("ask whoever pushed refs/heads/topic to cloud, then ccwuji save-push"),
                Some("1111111111111111111111111111111111111111"),
                None,
                None,
            ],
        ),
        (
            "checkout-missing-here",
            BranchPush::Diverged { remote_id: Some(id()), missing_here: true },
            (ExitCode::Refused, "remote-diverged"),
            vec!["the commit is saved here; cloud holds refs/heads/topic at 1111111111111111111111111111111111111111, this checkout's last checkpoint, but that commit is no longer in this repository, so it cannot be kept; nothing was pushed"],
            [
                Some("this checkout"),
                Some("ask whoever made this checkout; nothing on cloud was changed"),
                Some("1111111111111111111111111111111111111111"),
                None,
                None,
            ],
        ),
        (
            "checkout-remote-refused",
            BranchPush::RemoteRefused { why: "this request is denied".into() },
            (ExitCode::Refused, "push-refused"),
            vec!["the commit is saved here; cloud refused refs/heads/topic: this request is denied"],
            [
                Some("whoever runs cloud"),
                Some("fix what cloud refused, then ccwuji save-push"),
                None,
                None,
                Some("this request is denied"),
            ],
        ),
    ];
    check("refs/heads/topic", PushVerb::SavePush { holder: Holder::Checkout }, rows);
}

#[test]
fn push_answers_follow_the_publishing_contract() {
    let rows = vec![
        (
            "pushed",
            BranchPush::Pushed { id: id(), kept: None },
            (ExitCode::Done, "pushed"),
            vec!["pushed refs/heads/topic to cloud; cloud holds 1111111111111111111111111111111111111111"],
            [None, Some("nothing to do"), Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "pushed-kept",
            BranchPush::Pushed { id: id(), kept: Some("refs/wuji/checkpoints/cli/task/old".into()) },
            (ExitCode::Done, "pushed"),
            vec![
                "kept cloud's earlier refs/heads/topic at refs/wuji/checkpoints/cli/task/old",
                "pushed refs/heads/topic to cloud; cloud holds 1111111111111111111111111111111111111111",
            ],
            [
                None,
                Some("nothing to do"),
                Some("1111111111111111111111111111111111111111"),
                Some("refs/wuji/checkpoints/cli/task/old"),
                None,
            ],
        ),
        (
            "already",
            BranchPush::AlreadyThere { id: id() },
            (ExitCode::Done, "already-pushed"),
            vec!["refs/heads/topic on cloud is already at 1111111111111111111111111111111111111111"],
            [None, Some("nothing to do"), Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "remote-ahead",
            BranchPush::RemoteAhead { remote_id: id() },
            (ExitCode::Done, "remote-ahead"),
            vec![
                "cloud holds refs/heads/topic at 1111111111111111111111111111111111111111, which already contains 2222222222222222222222222222222222222222; nothing was pushed",
            ],
            [None, Some("nothing to do"), Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "mismatch-id",
            BranchPush::NotVerified { remote_id: Some(id()) },
            (ExitCode::Failure, "check-mismatch"),
            vec!["pushed refs/heads/topic to cloud, but cloud holds 1111111111111111111111111111111111111111; the commit is saved here"],
            [None, Some("ccwuji push topic"), Some("1111111111111111111111111111111111111111"), None, None],
        ),
        (
            "mismatch-empty",
            BranchPush::NotVerified { remote_id: None },
            (ExitCode::Failure, "check-mismatch"),
            vec!["pushed refs/heads/topic to cloud, but cloud holds nothing; the commit is saved here"],
            [None, Some("ccwuji push topic"), None, None, None],
        ),
        (
            "diverged",
            BranchPush::Diverged { remote_id: Some(id()), missing_here: false },
            (ExitCode::Refused, "remote-diverged"),
            vec![
                "cloud holds refs/heads/topic at 1111111111111111111111111111111111111111, which topic does not contain; nothing was pushed, and the remote keeps its commits",
            ],
            [
                Some("whoever else pushed refs/heads/topic to cloud"),
                Some("decide which line stands; Wuji pushes a branch only forward"),
                Some("1111111111111111111111111111111111111111"),
                None,
                None,
            ],
        ),
        (
            "missing-here",
            BranchPush::Diverged { remote_id: Some(id()), missing_here: true },
            (ExitCode::Refused, "remote-diverged"),
            vec![
                "cloud holds refs/heads/topic at 1111111111111111111111111111111111111111, which topic does not contain; nothing was pushed, and the remote keeps its commits",
            ],
            [
                Some("whoever else pushed refs/heads/topic to cloud"),
                Some("decide which line stands; Wuji pushes a branch only forward"),
                Some("1111111111111111111111111111111111111111"),
                None,
                None,
            ],
        ),
        (
            "deleted",
            BranchPush::Diverged { remote_id: None, missing_here: false },
            (ExitCode::Refused, "remote-diverged"),
            vec!["refs/heads/topic was deleted from cloud while this ran; nothing was pushed"],
            [Some("whoever else pushed refs/heads/topic to cloud"), Some("ccwuji push topic"), None, None, None],
        ),
        (
            "remote-refused",
            BranchPush::RemoteRefused { why: "policy".into() },
            (ExitCode::Refused, "push-refused"),
            vec!["cloud refused refs/heads/topic: policy"],
            [
                Some("whoever runs cloud"),
                Some("fix what cloud refused, then ccwuji push topic"),
                None,
                None,
                Some("policy"),
            ],
        ),
        (
            "unreachable",
            BranchPush::Unreachable { reason: "fatal: offline\nsecond line\n".into() },
            (ExitCode::Failure, "remote-unreachable"),
            vec!["cloud could not be reached: fatal: offline"],
            [None, Some("ccwuji push topic"), None, None, Some("fatal: offline\nsecond line")],
        ),
        (
            "local-hook",
            BranchPush::LocalHookRefused { output: vec!["first".into(), "second".into()] },
            (ExitCode::Refused, "push-refused"),
            vec![
                "this repository's pre-push hook refused the push to cloud; nothing was pushed",
                "output: first",
                "output: second",
            ],
            [
                Some("whoever maintains the pre-push hook"),
                Some("fix what it reports, then ccwuji push topic"),
                None,
                None,
                Some("first\nsecond"),
            ],
        ),
        (
            "failed",
            BranchPush::Failed { reason: "log failed".into() },
            (ExitCode::Failure, "push-failed"),
            vec!["pushing refs/heads/topic to cloud failed: log failed"],
            [None, Some("ccwuji push topic"), None, None, Some("log failed")],
        ),
    ];
    check("refs/heads/topic", PushVerb::Push { branch: "topic" }, rows);
}
