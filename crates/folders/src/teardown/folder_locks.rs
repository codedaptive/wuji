use crate::make::LockWait;

pub(crate) struct FolderLocks<'a> {
    pub wait: LockWait<'a>,
}
