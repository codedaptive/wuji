use super::LockName;

impl LockName {
    pub(crate) fn is_queued(&self) -> bool {
        match self {
            Self::Join(_) | Self::Folders | Self::Folder(_) => true,
            Self::Oplog | Self::Land | Self::Rename => false,
        }
    }
}
