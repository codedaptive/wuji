// codechi:test rit
//! evidence_error_report: the refusals record_evidence makes before git as exit 3, its git failure as exit 5, a held
//! op log lock as busy naming its holder.

use std::path::PathBuf;

use gitio::GitError;
use land::EvidenceError;
use oplog::{LockError, LockRecord, OplogError};

use super::evidence_error_report;
use crate::report::{ExitCode, OutValue};

#[test]
fn evidence_error_report_refuses_bad_words_and_fails_on_git() {
    let rows = [
        (
            EvidenceError::BadName { name: "Approval".to_string() },
            ExitCode::Refused,
            "refused",
            "\"Approval\" is not an evidence name (lowercase letters, digits and -, 1 to 40 characters); nothing was \
             recorded",
            "name the evidence with lowercase letters, digits and -, 1 to 40 characters, then repeat",
        ),
        (
            EvidenceError::BadDetail { detail: "a\nb".to_string() },
            ExitCode::Refused,
            "refused",
            "the detail \"a\\nb\" holds a line break, but a detail is one line; nothing was recorded",
            "give the detail as one line, then repeat",
        ),
        (
            EvidenceError::Git(GitError::refusal(Vec::new(), "bad object")),
            ExitCode::Failure,
            "failed",
            "evidence git: git: no exit code: bad object",
            "repeat the same command",
        ),
    ];
    for (error, exit, outcome, line, next) in rows {
        let report = evidence_error_report(&error);
        assert_eq!(
            (report.verb.as_str(), report.exit, report.outcome.as_str(), report.lines, report.owner, report.next),
            ("evidence", exit, outcome, vec![line.to_string()], None, next.to_string()),
            "{error:?}"
        );
        assert!(report.fields.is_empty(), "{error:?}");
    }
    let signing = EvidenceError::Git(GitError::refusal(Vec::new(), "could not sign the commit: fake signer: no key"));
    let report = evidence_error_report(&signing);
    assert_eq!(report.verb, "evidence");
    assert_eq!(
        (report.outcome.as_str(), report.next.as_str()),
        (
            "signing-failed",
            "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then \
             \u{FDD3}"
        )
    );
}

#[test]
fn a_held_op_log_lock_is_busy_naming_its_holder() {
    let oplog = OplogError::Lock(LockError::Held {
        path: PathBuf::from("/r/.git/wuji/locks/oplog.lock"),
        holder: LockRecord {
            start: None,
            pid: 4242,
            host: "build-7".to_string(),
            key: "join-a1b2".to_string(),
            since: 1_763_100_000,
        },
        removed_guards: Vec::new(),
    });
    let shown = oplog.to_string();
    let report = evidence_error_report(&EvidenceError::Oplog(oplog));
    assert_eq!((report.verb.as_str(), report.exit, report.outcome.as_str()), ("evidence", ExitCode::Busy, "busy"));
    assert_eq!(report.owner.as_deref(), Some("pid 4242 on build-7"));
    assert_eq!(report.next, "repeat the same command later");
    assert_eq!(
        report.fields,
        vec![
            ("holder_pid".to_string(), OutValue::Number(4242)),
            ("holder_host".to_string(), OutValue::Text("build-7".to_string())),
            ("holder_key".to_string(), OutValue::Text("join-a1b2".to_string())),
            ("since".to_string(), OutValue::Number(1_763_100_000)),
        ]
    );
    assert!(!format!("{report:?}").contains(&shown), "{report:?}");
}
