use super::ReleaseOutcome;

pub(crate) fn outcome_word(outcome: ReleaseOutcome) -> &'static str {
    match outcome {
        ReleaseOutcome::Opened => "opened",
        ReleaseOutcome::AlreadyOpen => "already-open",
        ReleaseOutcome::DryRun => "dry-run",
        ReleaseOutcome::NoReleasePolicy => "no-release-policy",
        ReleaseOutcome::BadReleasePolicy => "bad-release-policy",
        ReleaseOutcome::NoVersion => "no-version",
        ReleaseOutcome::NoTagForVersion => "no-tag-for-version",
        ReleaseOutcome::Usage => "usage",
        ReleaseOutcome::Refused => "refused",
        ReleaseOutcome::PinConflict => "pin-conflict",
        ReleaseOutcome::CopyConflict => "copy-conflict",
        ReleaseOutcome::LinePartlyOpen => "line-partly-open",
        ReleaseOutcome::KeptChanging => "kept-changing",
        ReleaseOutcome::PolicyChanged => "policy-changed",
        ReleaseOutcome::PushRefused => "push-refused",
        ReleaseOutcome::RemoteUnreachable => "remote-unreachable",
        ReleaseOutcome::PushFailed => "push-failed",
    }
}
