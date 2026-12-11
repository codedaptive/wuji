//! squash_part_error_report: each SquashPartError arm's report, and each JoinError arm's, in the cli's words, each
//! JoinError arm's with the line that nothing moved; none of land's, join's or gitio's texts.

use std::path::PathBuf;

use gitio::{GitError, HookedCommitRefusal, Oid};
use join::JoinError;
use land::{HookedCommitSquashError, LandingStateError, SquashPartError};
use oplog::{OpPhase, OpRecord, OpResult, RefMove};

use super::{hooked_squash_error_report, squash_part_error_report};
use crate::report::{ExitCode, OutValue, Report};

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

/// The squash ref, then the zone branch: the first two moves of every land-squash-part op.
const BOTH: [&str; 2] = ["refs/wuji/squash/core", "refs/heads/zone/core"];
/// A replay record's ref, which a new order's op moves after the two.
const REPLAY: &str = "refs/wuji/replayed/core/1111111111111111111111111111111111111111";

/// A land-squash-part record whose moves are `refnames`, in order.
fn moves_record(phase: OpPhase, refnames: &[&str]) -> OpRecord {
    let moves = refnames
        .iter()
        .map(|refname| RefMove { refname: refname.to_string(), old: None, new: Oid::parse(A).unwrap() })
        .collect();
    OpRecord { moves, ..record(phase) }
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
    // Only the first two moves are named; a replay record after them never is.
    let op_failed = refused(
        &["op op-7 moved nothing: refs/wuji/squash/core or refs/heads/zone/core was not at its expected value"],
        "the squash ref and the zone branch",
        "repeat the same command; it reads the refs afresh",
    );
    let op_repeated = refused(
        &["op key land-squash-part:refs/wuji/squash/core:op-7 is already done in the op log, so this attempt moved \
           neither refs/wuji/squash/core nor refs/heads/zone/core"],
        "the op log",
        "repeat the same command",
    );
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
            "Join Git signing",
            join(JoinError::Git(GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key"))),
            Report {
                outcome: "signing-failed".to_string(),
                owner: Some("whoever holds the signing key".to_string()),
                next: "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), \
                       then \u{FDD3}"
                    .to_string(),
                fields: vec![("output".to_string(), OutValue::Text("fake signer: no key".to_string()))],
                ..failed(&[
                    "the commit could not be signed: commit.gpgSign is on in this repository's git config",
                    "output: fake signer: no key",
                ])
            },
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
            SquashPartError::OpFailed(moves_record(OpPhase::Failed, &BOTH)),
            op_failed.clone(),
        ),
        (
            "OpFailed with a replay record",
            SquashPartError::OpFailed(moves_record(OpPhase::Failed, &[BOTH[0], BOTH[1], REPLAY])),
            op_failed,
        ),
        (
            "OpRepeated",
            SquashPartError::OpRepeated(moves_record(OpPhase::Done, &BOTH)),
            op_repeated.clone(),
        ),
        (
            "OpRepeated with a replay record",
            SquashPartError::OpRepeated(moves_record(OpPhase::Done, &[BOTH[0], BOTH[1], REPLAY])),
            op_repeated,
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(squash_part_error_report("squash", &error), expected, "{name}");
    }
}
