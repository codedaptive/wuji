use crate::squash::{read_wuji_trailers, SquashError};
use wuji_api::GitObjects;
use wuji_types::WujiTrailerError;

pub(crate) fn read_wuji_request<G: ?Sized + GitObjects>(git: &G, message: &str) -> Result<Option<String>, SquashError> {
    Ok(read_wuji_trailers(git, message)
        .map_err(|error| match error {
            WujiTrailerError::Git(e) => SquashError::Git(e),
            WujiTrailerError::ChangeId(e) => SquashError::ChangeId(e),
        })?
        .request)
}
