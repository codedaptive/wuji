// codechi:test zut

use super::{worst_outcome, ReleaseOutcome};

#[test]
fn worst_outcome_takes_the_highest_exit_and_the_first_on_a_tie() {
    use ReleaseOutcome::*;
    let rows: Vec<(Vec<ReleaseOutcome>, Option<ReleaseOutcome>)> = vec![
        (vec![], None),
        (vec![Opened], Some(Opened)),
        (vec![Opened, PinConflict, PushFailed], Some(PushFailed)),
        (vec![PushFailed, PinConflict, Opened], Some(PushFailed)),
        (vec![AlreadyOpen, KeptChanging], Some(KeptChanging)),
        (vec![Opened, AlreadyOpen], Some(Opened)),
        (vec![AlreadyOpen, Opened], Some(AlreadyOpen)),
        (vec![PushRefused, PinConflict], Some(PushRefused)),
        (vec![RemoteUnreachable, PushFailed], Some(RemoteUnreachable)),
        (vec![PushFailed, RemoteUnreachable], Some(PushFailed)),
        (vec![NoVersion, Refused], Some(Refused)),
        (vec![DryRun, NoVersion], Some(NoVersion)),
    ];
    for (outcomes, expected) in rows {
        assert_eq!(worst_outcome(&outcomes), expected, "{outcomes:?}");
    }
}
