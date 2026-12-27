// codechi:test zut

use super::{outcome_word, ReleaseOutcome};

#[test]
fn outcome_word_names_each_outcome() {
    let rows = [
        (ReleaseOutcome::Opened, "opened"),
        (ReleaseOutcome::AlreadyOpen, "already-open"),
        (ReleaseOutcome::DryRun, "dry-run"),
        (ReleaseOutcome::NoReleasePolicy, "no-release-policy"),
        (ReleaseOutcome::BadReleasePolicy, "bad-release-policy"),
        (ReleaseOutcome::NoVersion, "no-version"),
        (ReleaseOutcome::NoTagForVersion, "no-tag-for-version"),
        (ReleaseOutcome::Usage, "usage"),
        (ReleaseOutcome::Refused, "refused"),
        (ReleaseOutcome::PinConflict, "pin-conflict"),
        (ReleaseOutcome::CopyConflict, "copy-conflict"),
        (ReleaseOutcome::LinePartlyOpen, "line-partly-open"),
        (ReleaseOutcome::KeptChanging, "kept-changing"),
        (ReleaseOutcome::PolicyChanged, "policy-changed"),
        (ReleaseOutcome::PushRefused, "push-refused"),
        (ReleaseOutcome::RemoteUnreachable, "remote-unreachable"),
        (ReleaseOutcome::PushFailed, "push-failed"),
    ];
    for (outcome, word) in rows {
        assert_eq!(outcome_word(outcome), word, "{outcome:?}");
    }
}
