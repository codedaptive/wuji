// codechi:test zit
use ccvcslib::{Revision, SignedCommitOutcome};

use crate::signed_commit_from_vcs::signed_commit_from_vcs;
use wuji_types::{GitError, Oid};

const ID: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn converts_signed_commit_outcomes() {
    let cases = [
        ("signed", SignedCommitOutcome::Committed { commit: Revision(ID.into()), signed: true }, Some(ID), None),
        ("unsigned", SignedCommitOutcome::Committed { commit: Revision(ID.into()), signed: false }, Some(ID), None),
        (
            "signing failed",
            SignedCommitOutcome::SigningFailed { output: "error: no key\n".into() },
            None,
            Some("could not sign the commit: error: no key\n"),
        ),
        (
            "signing failed, no output",
            SignedCommitOutcome::SigningFailed { output: String::new() },
            None,
            Some("could not sign the commit"),
        ),
        ("commit not an id", SignedCommitOutcome::Committed { commit: Revision("abc".into()), signed: true }, None, None),
    ];
    for (name, outcome, commit, stderr) in cases {
        let actual = signed_commit_from_vcs(outcome);
        match (commit, stderr) {
            (Some(id), _) => assert_eq!(actual, Ok(Oid::parse(id).unwrap()), "{name}"),
            (None, Some(stderr)) => {
                assert_eq!(actual, Err(GitError { args: Vec::new(), code: None, stderr: stderr.into() }), "{name}")
            }
            (None, None) => assert_eq!(actual.expect_err(name).code, None, "{name}"),
        }
    }
}
