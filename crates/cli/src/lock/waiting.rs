use wuji_types::{LockName, LockRecord};

use super::wait_notice;

pub(super) fn waiting(name: &LockName) -> impl FnOnce(&LockRecord) + '_ {
    move |holder| wait_notice(name, holder)
}
