use verbs::context::branch_short_name;
use wuji_types::{branch_lock_key, CheckoutRecord, LockName};

pub(crate) fn checkout_branch_lock(record: &CheckoutRecord) -> LockName {
    LockName::Join(branch_lock_key(branch_short_name(&record.branch)))
}
