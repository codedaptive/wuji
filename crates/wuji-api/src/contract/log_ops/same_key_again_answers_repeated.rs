use crate::contract::{commit, ref_op, LogOwner};
use crate::{GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::ApplyOutcome;

pub fn same_key_again_answers_repeated<O: LogOwner, G: GitRefs + GitObjects + GitHistory>(
    make: impl Fn() -> O, git: impl Fn(&O) -> &G,
) {
    let owner = make();
    let log = owner.log();
    let git = git(&owner);
    let name = "refs/heads/topic";
    let tip = commit(git, &[], &[], "topic\n");
    let first = ref_op(&log, name, None, tip.clone());
    let ApplyOutcome::Done(record) = log.apply(&first).unwrap() else { panic!("expected Done") };
    let retry = ref_op(&log, name, None, tip.clone());
    assert_ne!(retry.op_id, first.op_id);
    assert_eq!(log.apply(&retry).unwrap(), ApplyOutcome::Repeated(record));
    assert_eq!(git.read_ref(name).unwrap(), Some(tip));
}
