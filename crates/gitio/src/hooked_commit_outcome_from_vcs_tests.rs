// codechi:test zit
use ccvcslib::{CommitHook, Revision, SignedHookedCommit};

use crate::hooked_commit_outcome_from_vcs::hooked_commit_outcome_from_vcs;
use wuji_types::{GitError, HookedCommitOutcome, HookedCommitRefusal, Oid};

const ID: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn converts_hooked_commits() {
    let signing = |stderr: &str| Err(Some(GitError { args: Vec::new(), code: None, stderr: stderr.into() }));
    let cases = [
        (
            "committed",
            SignedHookedCommit::Committed {
                commit: Revision(ID.into()),
                message: "edited\n\nTrailer: kept\n".into(),
                signed: false,
            },
            Ok(HookedCommitOutcome::Committed {
                commit: Oid::parse(ID).unwrap(),
                message: "edited\n\nTrailer: kept\n".into(),
            }),
        ),
        (
            "committed signed",
            SignedHookedCommit::Committed { commit: Revision(ID.into()), message: "m\n".into(), signed: true },
            Ok(HookedCommitOutcome::Committed { commit: Oid::parse(ID).unwrap(), message: "m\n".into() }),
        ),
        (
            "pre-commit refused",
            SignedHookedCommit::Refused { hook: CommitHook::PreCommit, exit: 3, output: "out\nerr\n".into() },
            Ok(HookedCommitOutcome::Refused(HookedCommitRefusal {
                hook: "pre-commit",
                code: 3,
                output: "out\nerr\n".into(),
            })),
        ),
        (
            "commit-msg killed",
            SignedHookedCommit::Refused { hook: CommitHook::CommitMsg, exit: 137, output: String::new() },
            Ok(HookedCommitOutcome::Refused(HookedCommitRefusal {
                hook: "commit-msg",
                code: 137,
                output: String::new(),
            })),
        ),
        (
            "signing failed",
            SignedHookedCommit::SigningFailed { output: "error: no key\n".into() },
            signing("could not sign the commit: error: no key\n"),
        ),
        (
            "signing failed, no output",
            SignedHookedCommit::SigningFailed { output: String::new() },
            signing("could not sign the commit"),
        ),
        (
            "commit not an id",
            SignedHookedCommit::Committed { commit: Revision("abc".into()), message: "m".into(), signed: false },
            Err(None),
        ),
    ];
    for (name, hooked, expected) in cases {
        let actual = hooked_commit_outcome_from_vcs(hooked);
        match expected {
            Ok(outcome) => assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")), outcome, "{name}"),
            Err(Some(error)) => assert_eq!(actual, Err(error), "{name}"),
            Err(None) => assert_eq!(actual.expect_err(name).code, None, "{name}"),
        }
    }
}
