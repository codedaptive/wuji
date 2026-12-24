// codechi:test zut
use super::{checkpoint_answer, Checkpoint::*};
use wuji_types::{Oid, PushLease, PushOutcome::{Pushed as Sent, Refused, UpToDate}, PushRef, PushRefusal::*};

#[test]
fn verifies_all_refs_and_prioritizes_lease_refusals_over_remote_reasons() {
    let tip = Oid::parse(&"a".repeat(40)).unwrap();
    let r = Oid::parse(&"b".repeat(40)).unwrap();
    let pushes = [
        PushRef { refname: "branch".into(), new: Some(tip.clone()), lease: PushLease::At(r.clone()) },
        PushRef { refname: "kept".into(), new: Some(r.clone()), lease: PushLease::Absent },
    ];
    let both = vec![(r.clone(), "kept".into()), (tip.clone(), "branch".into())];
    let moved = vec![(r.clone(), "branch".into())];
    let atomic = Refused(Other("atomic push failed".into()));
    for (case, count, outcomes, listed, expected) in [
        ("single", 1, vec![UpToDate], both.clone(), Pushed { id: tip.clone(), kept: None }),
        ("both", 2, vec![Sent, UpToDate], both, Pushed { id: tip.clone(), kept: Some("kept".into()) }),
        ("missing kept", 2, vec![Sent, Sent], vec![(tip.clone(), "branch".into())],
            NotVerified { remote_id: Some(tip.clone()) }),
        ("different", 1, vec![Sent], moved.clone(), NotVerified { remote_id: Some(r.clone()) }),
        ("tail", 1, vec![Sent], vec![(tip.clone(), "other/branch".into())], NotVerified { remote_id: None }),
        ("lease", 2, vec![Refused(Hook), Refused(StaleLease)], moved, Diverged { remote_id: Some(r), missing_here: false }),
        ("non-ff", 1, vec![Refused(NonFastForward)], vec![], Diverged { remote_id: None, missing_here: false }),
        ("hook", 2, vec![atomic.clone(), Refused(Hook)], vec![],
            RemoteRefused { why: "a hook on the remote refused it".into() }),
        ("other", 2, vec![Refused(Other("policy".into())), Refused(Hook)], vec![],
            RemoteRefused { why: "policy".into() }),
        ("atomic", 2, vec![atomic.clone(), atomic], vec![], RemoteRefused { why: "atomic push failed".into() }),
        ("count", 1, vec![], vec![], Failed { reason: "expected one outcome per pushed ref".into() }),
    ] {
        assert_eq!(checkpoint_answer(&tip, &pushes[..count], outcomes, &listed), expected, "{case}");
    }
}
