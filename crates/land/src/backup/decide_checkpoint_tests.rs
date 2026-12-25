// codechi:test zut
use super::decide_checkpoint;
use wuji_types::{BranchPush, Oid, PushLease, PushRef};

#[test]
fn leases_every_update_and_keeps_only_a_rewritten_verified_tip() {
    let tip = Oid::parse(&"a".repeat(40)).unwrap();
    let r = Oid::parse(&"b".repeat(40)).unwrap();
    let older = Oid::parse(&"c".repeat(40)).unwrap();
    let branch = PushRef { refname: "branch".into(), new: Some(tip.clone()), lease: PushLease::At(r.clone()) };
    let first = PushRef { lease: PushLease::Absent, ..branch.clone() };
    let keep = PushRef { refname: "kept".into(), new: Some(r.clone()), lease: PushLease::Absent };
    let absent = Some(("kept", false));
    let (behind, ahead, apart) = ((true, false), (false, true), (false, false));
    let diverged = Err(BranchPush::Diverged { remote_id: Some(r.clone()), missing_here: false });
    let pruned = Err(BranchPush::Diverged { remote_id: Some(r.clone()), missing_here: true });
    let past = Err(BranchPush::RemoteAhead { remote_id: r.clone() });
    for (case, id, ancestry, verified, present, kept, expected) in [
        ("equal", Some(&tip), apart, Some(&tip), true, absent, Err(BranchPush::AlreadyThere { id: tip.clone() })),
        ("first", None, apart, None, false, None, Ok(vec![first])),
        ("forward", Some(&r), behind, None, false, absent, Ok(vec![branch.clone()])),
        ("forward, no kept name", Some(&r), behind, None, false, None, Ok(vec![branch.clone()])),
        ("rewrite", Some(&r), apart, Some(&r), true, absent, Ok(vec![branch.clone(), keep])),
        ("kept", Some(&r), apart, Some(&r), true, Some(("kept", true)), Ok(vec![branch])),
        ("verified but not here", Some(&r), apart, Some(&r), false, absent, pruned),
        ("verified but not here, no kept name", Some(&r), apart, Some(&r), false, None, diverged.clone()),
        ("older checkpoint", Some(&r), apart, Some(&older), true, absent, diverged.clone()),
        ("older checkpoint not here", Some(&r), apart, Some(&older), false, absent, diverged.clone()),
        ("plain save", Some(&r), apart, None, true, absent, diverged.clone()),
        ("verified and here, no kept name", Some(&r), apart, Some(&r), true, None, diverged.clone()),
        ("remote past tip, no kept name", Some(&r), ahead, None, false, None, past),
        ("remote past tip, not the last verified push", Some(&r), ahead, Some(&older), false, absent, diverged),
    ] {
        assert_eq!(decide_checkpoint("branch", &tip, id, ancestry, verified, present, kept), expected, "{case}");
    }
}
