use crate::contract::{branch_pair, create_ref, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{ApplyOutcome, OpCaller, OpPhase, RefMove};

pub fn undo_puts_the_moved_ref_back<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let name = "refs/heads/topic";
    let (base, tip, _) = branch_pair(git, &[]);
    create_ref(git, name, &base);
    let op = ref_op(&log, name, Some(base.clone()), tip.clone());
    assert!(matches!(log.apply(&op).unwrap(), ApplyOutcome::Done(_)));
    assert_eq!(git.read_ref(name).unwrap(), Some(tip.clone()));
    let caller = OpCaller { key: "undo-topic".into(), actor: "undoer".into(), reason: "wrong tip".into() };
    let ApplyOutcome::Done(record) = log.undo(&[name.into()], &caller, &[]).unwrap() else {
        panic!("expected Done")
    };
    assert_eq!(git.read_ref(name).unwrap(), Some(base.clone()));
    assert_eq!(record.phase, OpPhase::Done);
    assert_ne!(record.op_id, op.op_id);
    assert_eq!(
        [&record.kind, &record.key, &record.actor, &record.reason],
        ["undo", "undo-topic", "undoer", "wrong tip"],
    );
    assert_eq!(record.moves, [RefMove { refname: name.into(), old: Some(tip), new: base }]);
    assert_eq!(log.read_op_log().unwrap().records.last(), Some(&record));
}
