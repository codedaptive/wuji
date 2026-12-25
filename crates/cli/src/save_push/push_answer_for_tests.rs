use wuji_types::Oid;
use land::Checkpoint;

use super::push_answer_for;
use verbs::report::ExitCode;

#[test]
fn checkpoint_answers_follow_the_save_push_contract() {
    let id = || Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let rows = [
        ("pushed", Checkpoint::Pushed { id: id(), kept: None }, ExitCode::Done, "pushed", vec!["pushed refs/heads/req/cli/task to cloud; cloud holds 1111111111111111111111111111111111111111"], None, None, Some(id()), None, None),
        ("pushed-kept", Checkpoint::Pushed { id: id(), kept: Some("refs/wuji/checkpoints/cli/task/old".into()) }, ExitCode::Done, "pushed", vec!["kept cloud's earlier refs/heads/req/cli/task at refs/wuji/checkpoints/cli/task/old", "pushed refs/heads/req/cli/task to cloud; cloud holds 1111111111111111111111111111111111111111"], None, None, Some(id()), Some("refs/wuji/checkpoints/cli/task/old"), None),
        ("already", Checkpoint::AlreadyThere { id: id() }, ExitCode::Done, "already-pushed", vec!["refs/heads/req/cli/task on cloud is already at 1111111111111111111111111111111111111111"], None, None, Some(id()), None, None),
        ("mismatch-id", Checkpoint::NotVerified { remote_id: Some(id()) }, ExitCode::Failure, "check-mismatch", vec!["pushed refs/heads/req/cli/task to cloud, but cloud holds 1111111111111111111111111111111111111111; the commit is saved here"], None, Some("ccwuji save-push"), Some(id()), None, None),
        ("mismatch-empty", Checkpoint::NotVerified { remote_id: None }, ExitCode::Failure, "check-mismatch", vec!["pushed refs/heads/req/cli/task to cloud, but cloud holds nothing; the commit is saved here"], None, Some("ccwuji save-push"), None, None, None),
        ("diverged", Checkpoint::Diverged { remote_id: Some(id()), missing_here: false }, ExitCode::Refused, "remote-diverged", vec!["the commit is saved here; cloud holds refs/heads/req/cli/task at 1111111111111111111111111111111111111111, which is not this request's last checkpoint and is not in this branch; nothing was pushed"], Some("whoever else pushed refs/heads/req/cli/task to cloud"), Some("ask whoever pushed refs/heads/req/cli/task to cloud, then ccwuji save-push"), Some(id()), None, None),
        ("deleted", Checkpoint::Diverged { remote_id: None, missing_here: false }, ExitCode::Refused, "remote-diverged", vec!["the commit is saved here; refs/heads/req/cli/task was deleted from cloud while this ran; nothing was pushed"], Some("whoever else pushed refs/heads/req/cli/task to cloud"), Some("ccwuji save-push"), None, None, None),
        ("missing-here", Checkpoint::Diverged { remote_id: Some(id()), missing_here: true }, ExitCode::Refused, "remote-diverged", vec!["the commit is saved here; cloud holds refs/heads/req/cli/task at 1111111111111111111111111111111111111111, this request's last checkpoint, but that commit is no longer in this repository, so it cannot be kept; nothing was pushed"], Some("this request"), Some("ask the zone coordinator; nothing on cloud was changed"), Some(id()), None, None),
        ("remote-refused", Checkpoint::RemoteRefused { why: "policy".into() }, ExitCode::Refused, "push-refused", vec!["the commit is saved here; cloud refused refs/heads/req/cli/task: policy"], Some("whoever runs cloud"), Some("fix what cloud refused, then ccwuji save-push"), None, None, Some("policy")),
        ("unreachable", Checkpoint::Unreachable { reason: "fatal: offline\nsecond line\n".into() }, ExitCode::Failure, "remote-unreachable", vec!["the commit is saved here; cloud could not be reached: fatal: offline"], None, Some("ccwuji save-push"), None, None, Some("fatal: offline\nsecond line")),
        ("local-hook", Checkpoint::LocalHookRefused { output: vec!["first".into(), "second".into()] }, ExitCode::Refused, "push-refused", vec!["the commit is saved here; this repository's pre-push hook refused the push to cloud; nothing was pushed", "output: first", "output: second"], Some("whoever maintains the pre-push hook"), Some("fix what it reports, then ccwuji save-push"), None, None, Some("first\nsecond")),
        ("failed", Checkpoint::Failed { reason: "log failed".into() }, ExitCode::Failure, "push-failed", vec!["the commit is saved here; pushing refs/heads/req/cli/task to cloud failed: log failed"], None, Some("ccwuji save-push"), None, None, Some("log failed")),
    ];
    let mut failures = Vec::new();
    for (name, input, exit, outcome, lines, owner, next, remote_commit, kept, reason) in rows {
        let result = std::panic::catch_unwind(|| {
        let answer = push_answer_for(&input, "cloud", "refs/heads/req/cli/task");
        assert_eq!(answer.exit, exit, "{name}");
        assert_eq!(answer.outcome, outcome, "{name}");
        assert_eq!(answer.lines, lines, "{name}");
        assert_eq!(answer.owner.as_deref(), owner, "{name}");
        assert_eq!(answer.next.as_deref(), next, "{name}");
        assert_eq!(answer.remote_commit, remote_commit, "{name}");
        assert_eq!(answer.kept.as_deref(), kept, "{name}");
        assert_eq!(answer.reason.as_deref(), reason, "{name}");
        });
        if result.is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
