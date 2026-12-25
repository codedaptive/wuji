// codechi:test rit
//! commit_signing_report: the signing line, the signer's output line by line, moved first when given, the output
//! field, and None for an error that is not a signing failure.

use wuji_types::GitError;

use super::commit_signing_report;
use crate::report::{ExitCode, OutValue, Report};

fn signing_report(verb: &str, lines: &[&str], next: &str, output: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Failure,
        outcome: "signing-failed".to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: Some("whoever holds the signing key".to_string()),
        next: next.to_string(),
        fields: vec![("output".to_string(), OutValue::Text(output.to_string()))],
    }
}

#[test]
fn a_commit_that_could_not_be_signed_reports_the_signer_output() {
    // gitio's signing failure: no args, no code, stderr "could not sign the commit" then ": <output>" when not empty.
    let two_lines = GitError::refusal(Vec::new(), "could not sign the commit: error: no key\nfatal: failed to sign");
    let rows = [
        (
            "two output lines, nothing moved",
            "save",
            two_lines.clone(),
            None,
            Some(signing_report(
                "save",
                &[
                    "the commit could not be signed: commit.gpgSign is on in this repository's git config",
                    "output: error: no key",
                    "output: fatal: failed to sign",
                ],
                "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
                 \u{FDD3}",
                "error: no key\nfatal: failed to sign",
            )),
        ),
        (
            "two output lines, moved first",
            "join",
            two_lines,
            Some("the snapshot ref moved to X"),
            Some(signing_report(
                "join",
                &[
                    "the snapshot ref moved to X",
                    "the commit could not be signed: commit.gpgSign is on in this repository's git config",
                    "output: error: no key",
                    "output: fatal: failed to sign",
                ],
                "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
                 \u{FDD3}",
                "error: no key\nfatal: failed to sign",
            )),
        ),
        (
            "empty output",
            "squash",
            GitError::refusal(Vec::new(), "could not sign the commit"),
            None,
            Some(signing_report(
                "squash",
                &["the commit could not be signed: commit.gpgSign is on in this repository's git config"],
                "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
                 \u{FDD3}",
                "",
            )),
        ),
        ("not a signing failure", "save", GitError::refusal(Vec::new(), "not a revision id"), None, None),
    ];
    for (name, verb, error, moved, expected) in rows {
        assert_eq!(commit_signing_report(verb, &error, moved), expected, "{name}");
    }
}
