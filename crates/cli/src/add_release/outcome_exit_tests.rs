// codechi:test zut

use super::{outcome_exit, ReleaseOutcome};

#[test]
fn outcome_exit_follows_the_outcome_table() {
    let rows = [
        (ReleaseOutcome::Opened, 0),
        (ReleaseOutcome::AlreadyOpen, 0),
        (ReleaseOutcome::DryRun, 0),
        (ReleaseOutcome::NoReleasePolicy, 2),
        (ReleaseOutcome::BadReleasePolicy, 2),
        (ReleaseOutcome::NoVersion, 2),
        (ReleaseOutcome::NoTagForVersion, 2),
        (ReleaseOutcome::Usage, 2),
        (ReleaseOutcome::Refused, 3),
        (ReleaseOutcome::PinConflict, 3),
        (ReleaseOutcome::CopyConflict, 3),
        (ReleaseOutcome::LinePartlyOpen, 3),
        (ReleaseOutcome::KeptChanging, 3),
        (ReleaseOutcome::PolicyChanged, 3),
        (ReleaseOutcome::PushRefused, 3),
        (ReleaseOutcome::RemoteUnreachable, 5),
        (ReleaseOutcome::PushFailed, 5),
    ];
    for (outcome, code) in rows {
        assert_eq!(outcome_exit(outcome) as i32, code, "{outcome:?}");
    }
}
