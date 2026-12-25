use crate::contract::LogOwner;
use crate::LogOps;
use wuji_types::OplogError;

pub fn restore_ref_names_must_be_full<O: LogOwner>(make: impl Fn() -> O) {
    let owner = make();
    let log = owner.log();
    log.check_restore_ref_names(&["refs/heads/topic".into()]).unwrap();
    let refused = log.check_restore_ref_names(&["refs/heads/topic".into(), "heads/topic".into()]);
    assert!(matches!(refused, Err(OplogError::BadMove { refname, .. }) if refname == "heads/topic"));
}
