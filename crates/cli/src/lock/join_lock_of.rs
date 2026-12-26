use wuji_types::{ListedRecord, LockName};

use crate::save::checkout_lock;

pub(crate) fn join_lock_of(record: &ListedRecord) -> LockName {
    match record {
        ListedRecord::Folder(record) => LockName::Join(record.zone.clone()),
        ListedRecord::Checkout(record) => checkout_lock(record),
    }
}
