use crate::contract::{commit, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{ApplyOutcome, OpPhase, ValuedRecord};

pub fn values_read_back_with_their_record<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let op = ref_op(&log, "refs/heads/topic", None, commit(git(&owner), &[], &[], "topic\n"));
    let values = vec![("zone".into(), "gitio".into()), ("branch".into(), "topic".into())];
    let ApplyOutcome::Done(record) = log.apply_with_values(&op, &values).unwrap().outcome else {
        panic!("expected Done")
    };
    assert_eq!(record.op_id, op.op_id);
    assert_eq!(record.phase, OpPhase::Done);
    assert_eq!(log.read_valued_log().unwrap().records.last(), Some(&ValuedRecord { record, values }));
}
