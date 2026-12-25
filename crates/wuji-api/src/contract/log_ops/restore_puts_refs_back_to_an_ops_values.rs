use crate::contract::{branch_pair, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{ApplyOutcome, OpCaller, OpPhase, RefMove};

pub fn restore_puts_refs_back_to_an_ops_values<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let (name, fresh) = ("refs/heads/topic", "refs/heads/fresh");
    let (base, tip, other) = branch_pair(git, &[("b", b"other")]);
    let first = ref_op(&log, name, None, base.clone());
    assert!(matches!(log.apply(&first).unwrap(), ApplyOutcome::Done(_)));
    let mut second = ref_op(&log, name, Some(base.clone()), tip.clone());
    second.key = "move-topic-again".into();
    second.moves.push(RefMove { refname: fresh.into(), old: None, new: other.clone() });
    assert!(matches!(log.apply(&second).unwrap(), ApplyOutcome::Done(_)));
    assert_eq!(git.read_ref(name).unwrap(), Some(tip));
    assert_eq!(git.read_ref(fresh).unwrap(), Some(other));
    let caller = OpCaller { key: "restore-topic".into(), actor: "contract".into(), reason: "go back".into() };
    let outcome = log.restore(&first.op_id, &[name.into(), fresh.into()], &caller, &[]).unwrap();
    let ApplyOutcome::Done(record) = outcome else { panic!("expected Done") };
    assert_eq!(git.read_ref(name).unwrap(), Some(base));
    assert_eq!(git.read_ref(fresh).unwrap(), None);
    assert_eq!(record.phase, OpPhase::Done);
    assert_eq!([&record.kind, &record.key], ["restore", "restore-topic"]);
    assert_eq!(log.read_op_log().unwrap().records.last(), Some(&record));
}
