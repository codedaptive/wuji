use crate::contract::{commit, create_ref, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{ApplyOutcome, Op, OpPhase};

pub fn apply_with_no_moves_logs_and_reads_back_done<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let name = "refs/heads/topic";
    let tip = commit(git, &[], &[], "topic\n");
    create_ref(git, name, &tip);
    let op = Op {
        op_id: log.new_op_id(),
        key: "move-topic".into(),
        kind: "move".into(),
        actor: "contract".into(),
        reason: "update topic".into(),
        at: log.unix_now(),
        moves: vec![],
    };
    let ApplyOutcome::Done(record) = log.apply(&op).unwrap() else { panic!("expected Done") };
    assert_eq!(record.phase, OpPhase::Done);
    assert_eq!(record.key, op.key);
    assert!(record.moves.is_empty());
    assert_eq!(git.read_ref(name).unwrap(), Some(tip));
    assert_eq!(log.read_op_log().unwrap().records.last(), Some(&record));
}
