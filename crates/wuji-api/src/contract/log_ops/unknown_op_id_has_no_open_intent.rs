use crate::contract::LogOwner;
use crate::LogOps;

pub fn unknown_op_id_has_no_open_intent<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    let log = owner.log();
    let dyn_log: &dyn LogOps = &log;
    assert_eq!(dyn_log.open_intent(&dyn_log.new_op_id()).unwrap(), None);
}
