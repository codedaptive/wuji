use wuji_types::LockName;

pub(crate) fn lock_name_is_queued(name: &LockName) -> bool {
    match name {
        LockName::Join(_) | LockName::Folders | LockName::Folder(_) => true,
        LockName::Oplog | LockName::Land | LockName::Rename => false,
    }
}
