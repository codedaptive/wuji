use folders::{FolderError, Presence};

pub(crate) fn skip_gone_folder<T, E>(
    read: Result<Option<T>, E>,
    presence: impl FnOnce() -> Result<Presence, FolderError>,
) -> Result<Option<T>, E> {
    read.or_else(|error| match presence() {
        Ok(Presence::Gone { .. }) | Err(FolderError::NotAFolder { .. }) => Ok(None),
        _ => Err(error),
    })
}
