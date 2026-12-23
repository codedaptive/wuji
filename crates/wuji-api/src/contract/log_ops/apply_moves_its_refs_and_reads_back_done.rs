use crate::contract::{commit, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{ApplyOutcome, OpPhase};

pub fn apply_moves_its_refs_and_reads_back_done<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let name = "refs/heads/topic";
    let tip = commit(git, &[], &[], "topic\n");
    let op = ref_op(&log, name, None, tip.clone());
    let ApplyOutcome::Done(record) = log.apply(&op).unwrap() else { panic!("expected Done") };
    assert_eq!(record.phase, OpPhase::Done);
    assert_eq!(record.key, op.key);
    assert_eq!(record.moves, op.moves);
    assert_eq!(git.read_ref(name).unwrap(), Some(tip));
    assert_eq!(log.read_op_log().unwrap().records.last(), Some(&record));
}
