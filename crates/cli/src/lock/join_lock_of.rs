use verbs::report::Report;
use wuji_types::{ListedRecord, LockName};

use crate::save::checkout_lock;

pub(crate) fn join_lock_of(verb: &str, record: &ListedRecord) -> Result<LockName, Report> {
    match record {
        ListedRecord::Folder(record) => Ok(LockName::Join(record.zone.clone())),
        ListedRecord::Checkout(record) => checkout_lock(verb, record),
    }
}
