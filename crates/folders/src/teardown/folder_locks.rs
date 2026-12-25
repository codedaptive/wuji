use wuji_types::LockWait;

pub(crate) struct FolderLocks<'a> {
    pub wait: LockWait<'a>,
}
