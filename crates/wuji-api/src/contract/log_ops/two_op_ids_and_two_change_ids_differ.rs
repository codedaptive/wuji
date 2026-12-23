use crate::contract::LogOwner;
use crate::LogOps;

pub fn two_op_ids_and_two_change_ids_differ<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    let log = owner.log();
    assert_ne!(log.new_op_id(), log.new_op_id());
    assert_ne!(log.new_change_id().unwrap(), log.new_change_id().unwrap());
}
