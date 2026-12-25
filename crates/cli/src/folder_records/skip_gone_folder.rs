use folders::Presence;

pub(crate) fn skip_gone_folder<T, E, P>(
    read: Result<Option<T>, E>,
    presence: impl FnOnce() -> Result<Presence, P>,
) -> Result<Option<T>, E> {
    read.or_else(|error| match presence() {
        Ok(Presence::Gone { .. }) => Ok(None),
        _ => Err(error),
    })
}
