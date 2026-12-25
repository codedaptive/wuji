// codechi:test zut
use wuji_types::{
    GitError, GuardFile, LandRefs, LockError, Oid, OpPhase, OpRecord, OplogError, PromoteError::*, PushRefusal,
};

use super::promote_error_report;
use verbs::report::ExitCode::{Busy, Failure, Refused};
use verbs::report::OutValue::{Bool, Text, Texts};

#[test]
fn promote_error_report_cases() {
    const OLD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const NEW: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    const AGAIN: &str = "ccwuji promote main \u{fdd0}HEAD~2\u{fdd1}";
    let found = Oid::parse(OLD).unwrap();
    let to = Oid::parse(NEW).unwrap();
    let file = GuardFile {
        refs: LandRefs { origin_branch: "dev".into(), integration_branch: "next".into(), remote: "other".into() },
        chain: Some("old hooks".into()),
        protected: vec!["first".into(), "candidate".into()],
    };
    let record = OpRecord {
        op_id: "op-2".into(), key: "k".into(), kind: "promote".into(), actor: "a".into(),
        reason: "advance".into(), at: 1, phase: OpPhase::Failed, moves: vec![], result: None,
    };
    for (error, exit, outcome, lines, owner, next, fields) in [
        (
            NotProtected { branch: "main".into() }, Refused, "refused",
            vec!["main is not a protected branch of this repository", "nothing moved"],
            Some("whoever sets up Wuji in this repository"),
            "ccwuji guard install --chain \u{fdd0}old hooks\u{fdd1} --protect first --protect candidate --protect main --actor <name>",
            vec![],
        ),
        (
            NotProtected { branch: "dev".into() }, Refused, "refused",
            vec!["dev is not a protected branch of this repository", "nothing moved"],
            Some("whoever sets up Wuji in this repository"),
            "nothing to do: dev is the origin branch, which ccwuji land publishes to; promote moves only protected branches",
            vec![],
        ),
        (
            NotProtected { branch: "next".into() }, Refused, "refused",
            vec!["next is not a protected branch of this repository", "nothing moved"],
            Some("whoever sets up Wuji in this repository"),
            "nothing to do: next is the integration branch, which ccwuji land moves; promote moves only protected branches",
            vec![],
        ),
        (
            CheckedOut { branch: "candidate".into(), paths: vec!["/work/candidate".into()] }, Refused, "checked-out",
            vec![
                "candidate is checked out at /work/candidate, so moving it would leave that checkout's files behind the branch",
                "nothing was pushed or moved",
            ],
            Some("whoever works in /work/candidate"),
            "git -C /work/candidate switch --detach, then repeat the same command",
            vec![("branch".into(), Text("candidate".into())), ("checked_out".into(), Texts(vec!["/work/candidate".into()]))],
        ),
        (
            NoCommit { commit: "HEAD~2".into() }, Refused, "refused",
            vec!["\"HEAD~2\" names no commit in this repository; nothing moved"], None,
            "name a commit git can resolve (its object ID, or a branch), then repeat", vec![],
        ),
        (
            NotForward { found: found.clone(), to: to.clone() }, Refused, "not-forward",
            vec![
                "main is at aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, which bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb does not hold: a protected branch moves only forward",
                "nothing moved or pushed",
            ],
            Some("whoever publishes this repository"), "promote a commit that holds aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            vec![("found".into(), Text(OLD.into())), ("to".into(), Text(NEW.into()))],
        ),
        (
            RemoteDiverged { found, to }, Refused, "remote-diverged",
            vec![
                "hub's main is at aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, which neither holds bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb nor is held by it",
                "nothing pushed or moved",
            ],
            Some("whoever publishes this repository"),
            "decide which line stands (Wuji moves a protected branch only forward), then ccwuji promote main \u{fdd0}HEAD~2\u{fdd1}",
            vec![("found".into(), Text(OLD.into())), ("to".into(), Text(NEW.into())), ("pushed".into(), Bool(false))],
        ),
        (
            PushRefused { refname: "refs/heads/main".into(), refusal: PushRefusal::Hook }, Refused, "refused",
            vec!["the remote hub refused the push of refs/heads/main: a hook on the remote declined it", "main was not moved here"],
            Some("the remote hub"), "clear what the remote refused, then ccwuji promote main \u{fdd0}HEAD~2\u{fdd1}", vec![],
        ),
        (
            PushNotRecorded { op_id: "op-1".into(), pushed: true }, Failure, "failed",
            vec!["the push ran (pushed) but the op log did not record it"], None, AGAIN, vec![],
        ),
        (
            PushNotRecorded { op_id: "op-1".into(), pushed: false }, Failure, "failed",
            vec!["the push ran (refused) but the op log did not record it"], None, AGAIN, vec![],
        ),
        (
            OpFailed(record), Failure, "failed", vec!["op op-2 failed to move refs/heads/main"], None, AGAIN, vec![],
        ),
        (
            Oplog(OplogError::Lock(LockError::Contended { path: "log".into(), removed_guards: vec![] })), Busy, "busy",
            vec!["the lock log kept changing hands; an earlier step of this promote may already have run"],
            None, "repeat the same command later", vec![],
        ),
        (
            Oplog(OplogError::Git(GitError::refusal(vec!["update-ref".into()], "failed\nmore"))), Failure, "failed",
            vec!["git failed inside the op log", "git update-ref exited with no exit code: failed"],
            None, "repeat the same command", vec![],
        ),
        (
            Oplog(OplogError::NotOpen { op_id: "op-1".into() }), Failure, "failed",
            vec!["the op log could not be read or written"], None, "repeat the same command", vec![],
        ),
        (
            Git(GitError::refusal(vec![], "internal")), Failure, "failed",
            vec!["git failed while reading refs or talking to the remote"], None, "repeat the same command", vec![],
        ),
    ] {
        let report = promote_error_report(&error, &file, "hub", "main", "HEAD~2");
        assert_eq!(report.verb, "promote");
        assert_eq!(report.exit, exit, "{error:?}");
        assert_eq!(report.outcome, outcome);
        assert_eq!(report.lines, lines);
        assert_eq!(report.owner.as_deref(), owner);
        assert_eq!(report.next, next);
        assert_eq!(report.fields, fields);
    }
}
