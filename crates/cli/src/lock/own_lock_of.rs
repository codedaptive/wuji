use wuji_types::{ListedRecord, LockName};

use crate::save::checkout_branch_lock;

pub(crate) fn own_lock_of(record: &ListedRecord) -> Option<LockName> {
    match record {
        ListedRecord::Folder(_) => None,
        ListedRecord::Checkout(record) => Some(checkout_branch_lock(record)),
    }
}
