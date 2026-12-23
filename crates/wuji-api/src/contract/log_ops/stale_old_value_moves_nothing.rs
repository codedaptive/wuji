use crate::contract::{branch_pair, create_ref, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{ApplyOutcome, OpPhase, OpResult, RefMove};

pub fn stale_old_value_moves_nothing<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let (base, tip, other) = branch_pair(git, &[("b", b"other")]);
    let name = "refs/heads/topic";
    let fresh = "refs/heads/fresh";
    create_ref(git, name, &tip);
    let mut op = ref_op(&log, fresh, None, other.clone());
    op.moves.push(RefMove { refname: name.into(), old: Some(base), new: other });
    let ApplyOutcome::Failed(record) = log.apply(&op).unwrap() else { panic!("expected Failed") };
    assert_eq!(record.phase, OpPhase::Failed);
    assert_eq!(record.result, Some(OpResult::Stale { refname: name.into(), actual: Some(tip.clone()) }));
    assert_eq!(git.read_ref(name).unwrap(), Some(tip));
    assert_eq!(git.read_ref(fresh).unwrap(), None);
}
