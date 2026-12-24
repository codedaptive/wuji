// codechi:test zut
use super::{decide_checkpoint, Checkpoint};
use wuji_types::{Oid, PushLease, PushRef};

#[test]
fn leases_every_update_and_keeps_only_a_rewritten_verified_tip() {
    let tip = Oid::parse(&"a".repeat(40)).unwrap();
    let r = Oid::parse(&"b".repeat(40)).unwrap();
    let older = Oid::parse(&"c".repeat(40)).unwrap();
    let branch = PushRef { refname: "branch".into(), new: Some(tip.clone()), lease: PushLease::At(r.clone()) };
    let first = PushRef { lease: PushLease::Absent, ..branch.clone() };
    let keep = PushRef { refname: "kept".into(), new: Some(r.clone()), lease: PushLease::Absent };
    let absent = Some(("kept", false));
    let diverged = Err(Checkpoint::Diverged { remote_id: Some(r.clone()), missing_here: false });
    let pruned = Err(Checkpoint::Diverged { remote_id: Some(r.clone()), missing_here: true });
    for (case, id, ancestor, verified, present, kept, expected) in [
        ("equal", Some(&tip), true, Some(&tip), true, absent, Err(Checkpoint::AlreadyThere { id: tip.clone() })),
        ("first", None, false, None, false, None, Ok(vec![first])),
        ("forward", Some(&r), true, None, false, absent, Ok(vec![branch.clone()])),
        ("rewrite", Some(&r), false, Some(&r), true, absent, Ok(vec![branch.clone(), keep])),
        ("kept", Some(&r), false, Some(&r), true, Some(("kept", true)), Ok(vec![branch])),
        ("verified but not here", Some(&r), false, Some(&r), false, absent, pruned.clone()),
        ("verified but not here, no kept name", Some(&r), false, Some(&r), false, None, pruned),
        ("older checkpoint", Some(&r), false, Some(&older), true, absent, diverged.clone()),
        ("older checkpoint not here", Some(&r), false, Some(&older), false, None, diverged.clone()),
        ("plain save", Some(&r), false, None, true, absent, diverged.clone()),
        ("no kept name", Some(&r), false, Some(&r), true, None, diverged),
    ] {
        assert_eq!(decide_checkpoint("branch", &tip, id, ancestor, verified, present, kept), expected, "{case}");
    }
}
