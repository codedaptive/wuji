use super::ReleaseOutcome;
use verbs::report::ExitCode;

pub(crate) fn outcome_exit(outcome: ReleaseOutcome) -> ExitCode {
    match outcome {
        ReleaseOutcome::Opened | ReleaseOutcome::AlreadyOpen | ReleaseOutcome::DryRun => ExitCode::Done,
        ReleaseOutcome::NoReleasePolicy
        | ReleaseOutcome::BadReleasePolicy
        | ReleaseOutcome::NoVersion
        | ReleaseOutcome::NoTagForVersion
        | ReleaseOutcome::Usage => ExitCode::Usage,
        ReleaseOutcome::Refused
        | ReleaseOutcome::PinConflict
        | ReleaseOutcome::CopyConflict
        | ReleaseOutcome::LinePartlyOpen
        | ReleaseOutcome::KeptChanging
        | ReleaseOutcome::PolicyChanged
        | ReleaseOutcome::PushRefused => ExitCode::Refused,
        ReleaseOutcome::RemoteUnreachable | ReleaseOutcome::PushFailed => ExitCode::Failure,
    }
}
