use crate::contract::LogOwner;
use crate::LogOps;

pub fn host_name_is_not_empty<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    assert!(!owner.log().host_name().unwrap().is_empty());
}
