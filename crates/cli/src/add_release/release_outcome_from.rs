use land::PolicyRefusal;

use super::ReleaseOutcome;

pub(crate) fn release_outcome_from(outcome: &land::ReleaseOutcome) -> ReleaseOutcome {
    match outcome {
        land::ReleaseOutcome::Opened => ReleaseOutcome::Opened,
        land::ReleaseOutcome::AlreadyOpen => ReleaseOutcome::AlreadyOpen,
        land::ReleaseOutcome::DryRun => ReleaseOutcome::DryRun,
        land::ReleaseOutcome::Policy(PolicyRefusal::NoPolicy { .. }) => ReleaseOutcome::NoReleasePolicy,
        land::ReleaseOutcome::Policy(PolicyRefusal::BadPolicy { .. }) => ReleaseOutcome::BadReleasePolicy,
        land::ReleaseOutcome::NoVersion { .. } => ReleaseOutcome::NoVersion,
        land::ReleaseOutcome::NoTagForVersion { .. } => ReleaseOutcome::NoTagForVersion,
        land::ReleaseOutcome::UnknownRole { .. } => ReleaseOutcome::Usage,
        land::ReleaseOutcome::UnknownRevision { .. } | land::ReleaseOutcome::RefMissing { .. } => ReleaseOutcome::Refused,
        land::ReleaseOutcome::PinConflict { .. } => ReleaseOutcome::PinConflict,
        land::ReleaseOutcome::CopyConflict { .. } => ReleaseOutcome::CopyConflict,
        land::ReleaseOutcome::LinePartlyOpen => ReleaseOutcome::LinePartlyOpen,
        land::ReleaseOutcome::KeptChanging { .. } => ReleaseOutcome::KeptChanging,
        land::ReleaseOutcome::PolicyChanged { .. } => ReleaseOutcome::PolicyChanged,
        land::ReleaseOutcome::PushRefused { .. } => ReleaseOutcome::PushRefused,
        land::ReleaseOutcome::RemoteUnreachable { .. } => ReleaseOutcome::RemoteUnreachable,
        land::ReleaseOutcome::PushFailed { .. } => ReleaseOutcome::PushFailed,
    }
}
