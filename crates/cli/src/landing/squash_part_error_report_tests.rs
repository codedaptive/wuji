//! squash_part_error_report: each SquashPartError arm's report, and each JoinError arm's, in the cli's words, each
//! JoinError arm's with the line that nothing moved; none of land's, join's or gitio's texts.

use std::path::PathBuf;

use gitio::{GitError, HookedCommitRefusal, Oid};
use join::JoinError;
use land::{HookedCommitSquashError, LandingStateError, SquashPartError};
use oplog::{OpPhase, OpRecord, OpResult};

use super::{hooked_squash_error_report, squash_part_error_report};
use crate::report::{ExitCode, Report};

const A: &str = "1111111111111111111111111111111111111111";

fn record(phase: OpPhase) -> OpRecord {
    OpRecord {
        op_id: "op-7".to_string(),
        key: "land-squash-part:refs/wuji/squash/core:op-7".to_string(),
        kind: "land-squash-part".to_string(),
        actor: "42@host".to_string(),
        reason: "r".to_string(),
        at: 5,
        phase,
        moves: Vec::new(),
        result: Some(OpResult::Moved),
    }
}

fn report(exit: ExitCode, lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "squash".to_string(),
        outcome: if exit == ExitCode::Refused { "refused" } else { "failed" }.to_string(),
        exit,
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: owner.map(str::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn each_squash_part_error_is_its_report() {
    let oid = || Oid::parse(A).unwrap();
    let refusal = || {
        HookedCommitSquashError::Refused(HookedCommitRefusal {
            hook: "pre-commit",
            code: 7,
            output: "out\n".to_string(),
        })
    };
    let join = |error: JoinError| SquashPartError::Join(error);
    let refused = |lines: &[&str], owner: &str, next: &str| report(ExitCode::Refused, lines, Some(owner), next);
    let failed = |lines: &[&str]| report(ExitCode::Failure, lines, None, "repeat the same command");
    let one_parent = "rewrite the zone's commits as one-parent commits with author dates, then repeat the same command";
    let rows = [
        ("Squash", SquashPartError::Squash(refusal()), hooked_squash_error_report("squash", &refusal())),
        (
            "State",
            SquashPartError::State(LandingStateError::Read {
                path: PathBuf::from("/r/.git/wuji/landing.json"),
                source: std::io::Error::other("disk gone"),
            }),
            failed(&["reading /r/.git/wuji/landing.json failed"]),
        ),
        (
            "Join Git",
            join(JoinError::Git(GitError::refusal(vec!["replay".to_string()], "fatal: gitio text"))),
            failed(&["git failed while replaying a zone commit", "nothing moved"]),
        ),
        (
            "Join OntoMissing",
            join(JoinError::OntoMissing(oid())),
            refused(
                &[
                    "commit 1111111111111111111111111111111111111111 does not exist here, so no zone commit can be \
                     replayed onto it",
                    "nothing moved",
                ],
                "the repository's objects",
                "fetch or restore commit 1111111111111111111111111111111111111111, then repeat the same command",
            ),
        ),
        (
            "Join TipMissing",
            join(JoinError::TipMissing("refs/heads/zone/core".to_string())),
            refused(
                &["refs/heads/zone/core does not exist, so it cannot be replayed", "nothing moved"],
                "the repository's branches",
                "create refs/heads/zone/core, then repeat the same command",
            ),
        ),
        (
            "Join MergeCommit",
            join(JoinError::MergeCommit(oid())),
            refused(
                &[
                    "zone commit 1111111111111111111111111111111111111111 is a merge, so replay cannot take it",
                    "nothing moved",
                ],
                "the zone's history",
                one_parent,
            ),
        ),
        (
            "Join RootCommit",
            join(JoinError::RootCommit(oid())),
            refused(
                &[
                    "zone commit 1111111111111111111111111111111111111111 has no parent, so replay cannot take it",
                    "nothing moved",
                ],
                "the zone's history",
                one_parent,
            ),
        ),
        (
            "Join EmptyAuthorDate",
            join(JoinError::EmptyAuthorDate(oid())),
            refused(
                &[
                    "zone commit 1111111111111111111111111111111111111111 has an empty author date, so replay cannot \
                     take it",
                    "nothing moved",
                ],
                "the zone's history",
                one_parent,
            ),
        ),
        (
            "Join TipNotReplayed",
            join(JoinError::TipNotReplayed("refs/heads/zone/core".to_string())),
            failed(&["git's replay gave no update for refs/heads/zone/core", "nothing moved"]),
        ),
        (
            "OpFailed",
            SquashPartError::OpFailed(record(OpPhase::Failed)),
            refused(
                &["op op-7 moved nothing: the squash ref was not at its expected value"],
                "the squash ref",
                "repeat the same command; it reads the refs afresh",
            ),
        ),
        (
            "OpRepeated",
            SquashPartError::OpRepeated(record(OpPhase::Done)),
            refused(
                &["op key land-squash-part:refs/wuji/squash/core:op-7 is already done in the op log, so nothing moved"],
                "the op log",
                "repeat the same command",
            ),
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(squash_part_error_report("squash", &error), expected, "{name}");
    }
}
