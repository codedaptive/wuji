// codechi:test rit
//! join_signing_report: a signing failure inside a Git or a Replay's Git is the signing-failed report with the
//! moved line first; any other error is None.

use gitio::GitError;
use wuji_types::{JoinError, JoinRunError};

use super::join_signing_report;

fn signing() -> GitError {
    GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key")
}

#[test]
fn a_signing_failure_at_either_depth_is_signing_failed() {
    let rows = [
        ("git", JoinRunError::Git(signing()), Some("signing-failed")),
        ("replay's git", JoinRunError::Replay(JoinError::Git(signing())), Some("signing-failed")),
        ("not signing", JoinRunError::Git(GitError::refusal(Vec::new(), "fatal: bad object")), None),
        ("no git", JoinRunError::ZoneMissing("refs/heads/zone/core".to_string()), None),
    ];
    for (name, error, outcome) in rows {
        let report = join_signing_report("resolve", &error, Some("the snapshot ref moved"));
        assert_eq!(report.as_ref().map(|report| report.outcome.as_str()), outcome, "{name}");
        if let Some(report) = report {
            assert_eq!(report.verb, "resolve", "{name}");
            assert_eq!(report.lines[0], "the snapshot ref moved", "{name}");
            assert_eq!(
                report.next,
                "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
                 \u{FDD3}",
                "{name}"
            );
        }
    }
}
