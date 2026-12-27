// codechi:test rit
use wuji_types::{GitError, JoinError, Oid};

use super::join_error_report;
use verbs::report::{ExitCode, OutValue, Report};

const A: &str = "1111111111111111111111111111111111111111";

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
fn each_join_error_is_its_report() {
    let oid = || Oid::parse(A).unwrap();
    let refused = |lines: &[&str], owner: &str, next: &str| report(ExitCode::Refused, lines, Some(owner), next);
    let failed = |lines: &[&str]| report(ExitCode::Failure, lines, None, "repeat the same command");
    let one_parent = "rewrite the zone's commits as one-parent commits with author dates, then repeat the same command";
    let rows = [
        (
            "Git",
            JoinError::Git(GitError {
                args: vec!["replay".into(), "--onto".into(), "abc".into()],
                code: Some(128),
                stderr: "fatal: replay text 5521\nsecond line\n".into(),
            }),
            failed(&[
                "git failed while replaying a zone commit: git replay --onto abc: exit code 128: fatal: replay text 5521\nsecond line",
                "nothing moved",
            ]),
        ),
        (
            "Git signing",
            JoinError::Git(GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key")),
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
            "OntoMissing",
            JoinError::OntoMissing(oid()),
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
            "TipMissing",
            JoinError::TipMissing("refs/heads/zone/core".to_string()),
            refused(
                &["refs/heads/zone/core does not exist, so it cannot be replayed", "nothing moved"],
                "the repository's branches",
                "create refs/heads/zone/core, then repeat the same command",
            ),
        ),
        (
            "MergeCommit",
            JoinError::MergeCommit(oid()),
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
            "RootCommit",
            JoinError::RootCommit(oid()),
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
            "EmptyAuthorDate",
            JoinError::EmptyAuthorDate(oid()),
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
            "TipNotReplayed",
            JoinError::TipNotReplayed("refs/heads/zone/core".to_string()),
            failed(&["git's replay gave no update for refs/heads/zone/core", "nothing moved"]),
        ),
        (
            "PausedOffLine",
            JoinError::PausedOffLine {
                paused: oid(),
                tip: Oid::parse("2222222222222222222222222222222222222222").unwrap(),
            },
            Report {
                fields: vec![(
                    "fresh_replay".to_string(),
                    OutValue::Object(vec![
                        ("tip".to_string(), OutValue::Text("2222222222222222222222222222222222222222".to_string())),
                        ("files".to_string(), OutValue::Null),
                        ("state".to_string(), OutValue::Null),
                    ]),
                )],
                ..refused(
                    &[
                        "111111111111 is a partner's commit a bridge merge keeps, so its resolution is not replayed",
                        "nothing moved",
                    ],
                    "the zone's coordinator",
                    "put the files the paused replay wrote back as 222222222222 has them (remove those it lacks), \
                     remove its state file by hand, then repeat the same command",
                )
            },
        ),
    ];
    for (name, error, expected) in rows {
        assert_eq!(join_error_report("squash", &error), expected, "{name}");
    }
}
