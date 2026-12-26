use wuji_types::{branch_lock_key, LockName};

use crate::args::LockNeed;

pub fn lock_name_for(need: LockNeed, zone: &str) -> Option<LockName> {
    match need {
        LockNeed::NoLock => None,
        LockNeed::Join => Some(LockName::Join(zone.to_string())),
        LockNeed::Branch => Some(LockName::Join(branch_lock_key(zone))),
        LockNeed::Land => Some(LockName::Land),
        LockNeed::Folders => Some(LockName::Folders),
        LockNeed::FromRefs | LockNeed::FromFolder => None,
    }
}
